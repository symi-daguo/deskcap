//! Accessibility focused-text polling — primary path for Electron/IME when
//! CGEventTap does not deliver keyboard events.

use crate::engine::CaptureEngine;
use crate::ime::{has_cjk, strip_ime_composing};
use active_win_pos_rs::get_active_window;
use std::ffi::c_void;
use std::os::raw::c_longlong;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::cell::Cell;
use std::time::{Duration, Instant};

type AXUIElementRef = *mut c_void;
type CFTypeRef = *const c_void;
type CFStringRef = *const c_void;
type CFAllocatorRef = *const c_void;
type CFArrayRef = *const c_void;

const AX_OK: i32 = 0;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXUIElementCreateSystemWide() -> AXUIElementRef;
    fn AXUIElementCreateApplication(pid: i32) -> AXUIElementRef;
    fn AXUIElementGetPid(element: AXUIElementRef, pid: *mut i32) -> i32;
    fn AXUIElementCopyAttributeValue(
        element: AXUIElementRef,
        attribute: CFStringRef,
        value: *mut CFTypeRef,
    ) -> i32;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFStringCreateWithCString(
        alloc: CFAllocatorRef,
        cStr: *const i8,
        encoding: u32,
    ) -> CFStringRef;
    fn CFStringGetTypeID() -> CUlong;
    fn CFArrayGetTypeID() -> CUlong;
    fn CFGetTypeID(cf: CFTypeRef) -> CUlong;
    fn CFStringGetLength(theString: CFStringRef) -> c_longlong;
    fn CFStringGetCharacters(theString: CFStringRef, range: CFRange, buffer: *mut u16);
    fn CFArrayGetCount(theArray: CFArrayRef) -> c_longlong;
    fn CFArrayGetValueAtIndex(theArray: CFArrayRef, idx: c_longlong) -> *const c_void;
    fn CFRelease(cf: CFTypeRef);
}

type CUlong = u64;

#[repr(C)]
struct CFRange {
    location: c_longlong,
    length: c_longlong,
}

static KEY_VIA_AX: AtomicU64 = AtomicU64::new(0);
static FORCE_POLL: AtomicBool = AtomicBool::new(false);

pub fn ax_chars_captured() -> u64 {
    KEY_VIA_AX.load(Ordering::SeqCst)
}

pub fn request_force_poll() {
    FORCE_POLL.store(true, Ordering::SeqCst);
}

pub fn is_chat_app_name(name: &str) -> bool {
    crate::ime::is_chat_app_name(name)
}

fn cfstr(s: &str) -> CFStringRef {
    let mut buf = s.as_bytes().to_vec();
    buf.push(0);
    unsafe { CFStringCreateWithCString(ptr::null(), buf.as_ptr() as *const i8, 0x0800_0100) }
}

fn cfstring_to_string(s: CFStringRef) -> Option<String> {
    if s.is_null() {
        return None;
    }
    unsafe {
        if CFGetTypeID(s as CFTypeRef) != CFStringGetTypeID() {
            return None;
        }
        let len = CFStringGetLength(s);
        if len <= 0 || len > 80_000 {
            return Some(String::new());
        }
        let mut utf16 = vec![0u16; len as usize];
        CFStringGetCharacters(
            s,
            CFRange {
                location: 0,
                length: len,
            },
            utf16.as_mut_ptr(),
        );
        Some(String::from_utf16_lossy(&utf16))
    }
}

fn copy_attr(el: AXUIElementRef, name: &str) -> Option<CFTypeRef> {
    let attr = cfstr(name);
    if attr.is_null() {
        return None;
    }
    let mut val: CFTypeRef = ptr::null();
    let err = unsafe { AXUIElementCopyAttributeValue(el, attr, &mut val) };
    unsafe { CFRelease(attr as CFTypeRef) };
    if err != AX_OK || val.is_null() {
        return None;
    }
    Some(val)
}

fn role_of(el: AXUIElementRef) -> String {
    copy_attr(el, "AXRole")
        .and_then(|r| {
            let s = cfstring_to_string(r as CFStringRef);
            unsafe { CFRelease(r) };
            s
        })
        .unwrap_or_default()
}

fn value_of(el: AXUIElementRef) -> Option<String> {
    let mut value = copy_attr(el, "AXValue").and_then(|v| {
        let s = cfstring_to_string(v as CFStringRef);
        unsafe { CFRelease(v) };
        s
    });
    if value.as_ref().map(|s| s.is_empty()).unwrap_or(true) {
        if let Some(v) = copy_attr(el, "AXSelectedText") {
            value = cfstring_to_string(v as CFStringRef);
            unsafe { CFRelease(v) };
        }
    }
    // 1.0.6 — 可编辑输入框的 AXValue == "" 是合法「空框」状态（返回 Some("")），
    // 不能 filter 成 None：否则空框被当成「读不到焦点」而 reset 状态机，
    // 发送/清空后的下一段语音会被误当首次基线而切掉开头或整段丢失。
    if let Some(val) = value.as_ref() {
        if val.is_empty() && role_looks_editable(&role_of(el)) {
            return Some(String::new());
        }
    }
    value.filter(|s| !s.is_empty())
}

fn placeholder_of(el: AXUIElementRef) -> String {
    copy_attr(el, "AXPlaceholderValue")
        .and_then(|v| {
            let s = cfstring_to_string(v as CFStringRef);
            unsafe { CFRelease(v) };
            s
        })
        .unwrap_or_default()
}

fn role_looks_editable(role: &str) -> bool {
    let role_l = role.to_lowercase();
    role_l.contains("text")
        || role_l.contains("edit")
        || role == "AXComboBox"
        || role == "AXSearchField"
        || role == "AXWebArea"
        || role == "AXTextField"
        || role == "AXTextArea"
}

fn role_ok_for_chat(role: &str) -> bool {
    role_looks_editable(role)
        || role == "AXGroup"
        || role == "AXScrollArea"
        || role == "AXSplitGroup"
        || role.is_empty()
}

fn accept_value(role: &str, value: &str, chat_mode: bool) -> bool {
    let n = value.chars().count();
    if n == 0 || n > 12_000 {
        return false;
    }
    // Skip Finder-ish / path noise
    if value.contains("/Users/") || value.contains("/Applications/") || value.contains(".app/") {
        return false;
    }
    if role_looks_editable(role) {
        return true;
    }
    if chat_mode && role_ok_for_chat(role) && n <= 800 {
        return true;
    }
    // 1.0.6 — 去掉裸 `n <= 800` 兜底：以前非编辑角色（AXStaticText 等）也会被放行，
    // 实测把 Clash 节点名「🇭🇰 Super 香港01」、页面字符串「rangeDom」当成打字采集。
    false
}

thread_local! {
    /// 本轮 AX 遍历的截止时刻。`None` = 不限（由入口显式开启）。
    /// 2026-10-20 — 微信的 AX 树很深，`recover_chinese_before_send` 实测
    /// 单次耗时 1.6–4.3 s，全部阻塞在 input_worker 上（日志 15 条
    /// `ERROR lag input_worker`）。AX 只是"尽力把拼音升级成汉字"的
    /// best-effort 优化，**不该为它卡住用户输入** —— 超预算就返回 None，
    /// 上层自然退回拼音 buffer。
    static AX_DEADLINE: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// 开启一次遍历预算（毫秒）。要在每次顶层 AX 读取前调用。
pub fn begin_ax_budget(ms: u64) {
    AX_DEADLINE.with(|d| d.set(Some(Instant::now() + Duration::from_millis(ms))));
}

/// 预算是否已耗尽。遍历的每个节点都要查 —— 这是唯一能打断递归的办法
/// （AX 调用本身不可取消）。
fn ax_over_budget() -> bool {
    AX_DEADLINE.with(|d| match d.get() {
        Some(t) => Instant::now() >= t,
        None => false,
    })
}

fn text_from_element(el: AXUIElementRef, depth: usize, chat_mode: bool) -> Option<(String, String, String)> {
    // 深度上限 8 层 + 时间预算，两者任一触发即放弃这棵子树。
    if depth > 8 || ax_over_budget() {
        return None;
    }
    let max_depth = if chat_mode { 10 } else { 5 };
    if el.is_null() || depth > max_depth {
        return None;
    }
    let role = role_of(el);
    if let Some(value) = value_of(el) {
        if value.is_empty() && role_looks_editable(&role) {
            let ph = placeholder_of(el);
            return Some((role, value, ph));
        }
        if accept_value(&role, &value, chat_mode) {
            let n = value.chars().count();
            let ph = placeholder_of(el);
            if role_looks_editable(&role) && (n <= 2000 || role.contains("Text")) {
                return Some((role, value, ph));
            }
            if chat_mode && n <= 500 {
                return Some((role, value, ph));
            }
        }
    }

    if let Some(focused) = copy_attr(el, "AXFocusedUIElement") {
        let hit = text_from_element(focused as AXUIElementRef, depth + 1, chat_mode);
        unsafe { CFRelease(focused) };
        if hit.is_some() {
            return hit;
        }
    }

    let children = copy_attr(el, "AXChildren")?;
    let child_cap = if chat_mode { 48 } else { 24 };
    let out = unsafe {
        if CFGetTypeID(children) != CFArrayGetTypeID() {
            CFRelease(children);
            return None;
        }
        let count = CFArrayGetCount(children as CFArrayRef).min(child_cap);
        let mut best: Option<(String, String, String)> = None;
        for i in 0..count {
            let child = CFArrayGetValueAtIndex(children as CFArrayRef, i) as AXUIElementRef;
            if child.is_null() {
                continue;
            }
            if let Some((r, v, ph)) = text_from_element(child, depth + 1, chat_mode) {
                let n = v.chars().count();
                if role_looks_editable(&r) && n <= 2000 {
                    best = Some((r, v, ph));
                    break;
                }
            }
        }
        CFRelease(children);
        best
    };
    out
}

fn focused_text(chat_mode: bool) -> Option<(String, String, String)> {
    unsafe {
        // 1.0.6 — 校验焦点元素所属进程与前台进程一致：窗口切换瞬间防止把旧/新窗口标题串到别的 app 下。
        let front_pid = get_active_window().ok().map(|w| w.process_id as i32).unwrap_or(0);
        let system = AXUIElementCreateSystemWide();
        if !system.is_null() {
            if let Some(focused) = copy_attr(system, "AXFocusedUIElement") {
                let mut el_pid: i32 = 0;
                let pid_err = AXUIElementGetPid(focused as AXUIElementRef, &mut el_pid);
                if pid_err == AX_OK && front_pid != 0 && el_pid != front_pid {
                    CFRelease(focused);
                    CFRelease(system as CFTypeRef);
                    return None;
                }
                let hit = text_from_element(focused as AXUIElementRef, 0, chat_mode);
                CFRelease(focused);
                CFRelease(system as CFTypeRef);
                if hit.is_some() {
                    return hit;
                }
            } else {
                CFRelease(system as CFTypeRef);
            }
        }

        let pid = get_active_window().ok()?.process_id as i32;
        if pid <= 0 {
            return None;
        }
        let app = AXUIElementCreateApplication(pid);
        if app.is_null() {
            return None;
        }
        let hit = text_from_element(app, 0, chat_mode);
        CFRelease(app as CFTypeRef);
        hit
    }
}

/// One-shot read for chat send click (WeChat input before it clears).
pub fn snapshot_committed_text(chat_mode: bool) -> Option<String> {
    // 250 ms 预算：本机 AX 读一屏文本远用不了这么久；超时说明树异常深
    // （微信），宁可退回拼音也不卡输入线程。
    begin_ax_budget(250);
    let (_, value, _) = focused_text(chat_mode)?;
    let committed = strip_ime_composing(&value);
    if committed.is_empty() {
        return None;
    }
    Some(committed)
}

pub fn spawn_ax_text_poller(engine: Arc<CaptureEngine>) {
    let _ = thread::Builder::new()
        .name("deskcap-ax-text".into())
        .spawn(move || {
            let mut delta = crate::text_delta::ComposerDelta::default();
            loop {
                thread::sleep(Duration::from_millis(
                    if FORCE_POLL.swap(false, Ordering::SeqCst) {
                        40
                    } else {
                        160
                    },
                ));
                if !engine.is_capturing() {
                    delta.reset();
                    continue;
                }
                if !engine.config.read().capture_keyboard {
                    continue;
                }
                if !engine.gate_input() {
                    continue;
                }
                let app = engine.current_app_name().unwrap_or_default();
                if app.contains("DeskCap") {
                    continue;
                }

                let chat = is_chat_app_name(&app);
                let Some((role, value, ph)) = focused_text(chat) else {
                    // 读不到焦点（瞬态切换/无焦点窗口）不清状态：切 app 时 feed 会按 app 自动重置。
                    continue;
                };
                if !chat && !role_looks_editable(&role) {
                    continue;
                }

                // 语音听写 / 语音输入不走键盘 KeyDown，直接把成句文字插入输入框（insertText）。
                // 这里监听输入框文本增量即可完整拿到汉字；placeholder 与空值归一为 ""，不污染状态。
                // 非 chat 正文不能调 strip_ime_composing（它会把含汉字文本开头的正常英文剥掉，
                // 也会把窗口标题开头剥掉后拼到正文里）；仅 chat 拼音混排才剥首尾拉丁。
                let cleaned = if chat {
                    crate::text_delta::strip_invisibles(&strip_ime_composing(&value))
                } else {
                    crate::text_delta::strip_invisibles(&value)
                };
                let text = if crate::text_delta::is_placeholder_text(&cleaned, Some(&ph)) {
                    ""
                } else {
                    cleaned.trim()
                };

                if let Some((removed, added)) = delta.feed(&app, text) {
                    // 微信/企微键盘拼音 Latin 由 EventTap staging 处理，AX 只补汉字（语音/听写上屏含汉字）。
                    if chat && !has_cjk(&added) {
                        continue;
                    }
                    KEY_VIA_AX.fetch_add(added.chars().count() as u64, Ordering::SeqCst);
                    engine.ingest_observed_delta(&added, &removed);
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_trailing_pinyin_after_cjk() {
        let s = "你这个目录页是我模版的格式吗？shou";
        assert_eq!(strip_ime_composing(s), "你这个目录页是我模版的格式吗？");
    }

    #[test]
    fn strips_leading_pinyin_before_cjk() {
        let s = "shou uye你这个目录页是我模版的格式吗？首页";
        assert_eq!(strip_ime_composing(s), "你这个目录页是我模版的格式吗？首页");
    }

    #[test]
    fn keeps_pure_english() {
        assert_eq!(strip_ime_composing("hello world"), "hello world");
    }

}
