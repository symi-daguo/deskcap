//! macOS: keep DeskCap拼音 **listed** in HIToolbox without TISSelect / swift
//! (those spam TCC dialogs and can break typing). DeskCap.app self-heals the
//! enabled list — customers never run scripts.

#[cfg(target_os = "macos")]
use std::path::PathBuf;
#[cfg(target_os = "macos")]
use std::process::Command;
#[cfg(target_os = "macos")]
use std::time::Duration;

#[cfg(target_os = "macos")]
const IME_BUNDLE_ID: &str = "com.office.deskcap.inputmethod.symi";
#[cfg(target_os = "macos")]
const IME_INSTALL_DIR: &str = "/Library/Input Methods/DeskCapIME.app";

#[cfg(target_os = "macos")]
pub fn ensure_ime_listed() {
    if !PathBuf::from(IME_INSTALL_DIR).is_dir() {
        return;
    }
    // 1.0.4 — 快速路径：列表里已有本输入法就直接返回。
    // 此前每 90s 无条件起一次 python3（解释器启动 ~50–100ms CPU、数十 MB 瞬时
    // 内存）+ `defaults export` + plistlib 解析；绝大多数时候结果都是 `skip`。
    // 改成先问 `defaults read`（系统小工具，几 ms），只有真的缺条目才走修复脚本。
    if let Ok(out) = Command::new("/usr/bin/defaults")
        .args(["read", "com.apple.HIToolbox", "AppleEnabledInputSources"])
        .output()
    {
        if out.status.success() && String::from_utf8_lossy(&out.stdout).contains(IME_BUNDLE_ID) {
            return;
        }
    }
    match Command::new("/usr/bin/python3")
        .arg("-c")
        .arg(
            r#"
import subprocess, plistlib, pathlib, os, sys
if not os.path.isdir("/Library/Input Methods/DeskCapIME.app"):
    raise SystemExit(0)
raw = subprocess.check_output(["defaults", "export", "com.apple.HIToolbox", "-"])
data = plistlib.loads(raw)
enabled = data.get("AppleEnabledInputSources", [])
# Skip import when DeskCap is already listed — rewriting HIToolbox freezes input switching.
if any("symi" in str(e).lower() for e in enabled):
    print("skip")
    raise SystemExit(0)
keep = []
for e in enabled:
    s = str(e).lower()
    if any(x in s for x in ("deskcap", "symi", "mini", "wetype")):
        continue
    keep.append(e)
if not any(e.get("KeyboardLayout Name") == "ABC" for e in keep):
    keep.append({"InputSourceKind": "Keyboard Layout", "KeyboardLayout ID": 252, "KeyboardLayout Name": "ABC"})
if not any("ITABC" in str(e) for e in keep):
    keep.append({"Bundle ID": "com.apple.inputmethod.SCIM",
                 "Input Mode": "com.apple.inputmethod.SCIM.ITABC",
                 "InputSourceKind": "Input Mode"})
keep.append({"Bundle ID": "com.office.deskcap.inputmethod.symi",
             "InputSourceKind": "Keyboard Input Method"})
keep.append({"Bundle ID": "com.office.deskcap.inputmethod.symi",
             "Input Mode": "com.office.deskcap.inputmethod.symi.pinyin",
             "InputSourceKind": "Input Mode"})
data["AppleEnabledInputSources"] = keep
p = pathlib.Path.home() / "Library/Application Support/DeskCap/hit-stable.plist"
p.write_bytes(plistlib.dumps(data))
subprocess.check_call(["defaults", "import", "com.apple.HIToolbox", str(p)])
print("ok")
"#,
        )
        .output()
    {
        Ok(o) if o.status.success() => {
            let out = String::from_utf8_lossy(&o.stdout);
            if !out.contains("skip") {
                crate::logutil::info("ime-list ok");
            }
        }
        Ok(o) => {
            let err = String::from_utf8_lossy(&o.stderr);
            crate::logutil::warn(&format!("ime-list failed: {err}"));
        }
        Err(e) => crate::logutil::warn(&format!("ime-list spawn: {e}")),
    }
}

#[cfg(target_os = "macos")]
pub fn spawn_ime_keepalive() {
    std::thread::Builder::new()
        .name("deskcap-ime-keepalive".into())
        .spawn(move || {
            std::thread::sleep(Duration::from_secs(3));
            ensure_ime_listed();
            loop {
                std::thread::sleep(Duration::from_secs(90));
                ensure_ime_listed();
            }
        })
        .ok();
}

#[cfg(not(target_os = "macos"))]
pub fn spawn_ime_keepalive() {}
