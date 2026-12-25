//! 输入框文本增量状态机（macOS AX 与 Windows UIA 共用）。
//!
//! 解决 1.0.5 实测确认的四个问题（语音输入场景最严重）：
//! 1. `prev.is_empty()` 就把首次读到的整段当「基线」吞掉 —— 语音输入每说完一段清空输入框后，
//!    下一段的开头（甚至整段）都被跳过；切窗口回来再说的话也被吞。
//! 2. 富文本输入框把 placeholder 当 `AXValue` 返回（如「今天帮你做些什么…」），污染 `prev`
//!    并与后续真实语音做 LCP，产生错位的 backspace + append，输出重复错乱片段。
//! 3. 非输入框（`AXStaticText` 等）被宽泛的 `n <= 800` 兜底放行 —— 采到 Clash 节点名、`rangeDom` 等 UI 文本。
//! 4. 把全文 diff 的 `remove` 模拟成键盘 Backspace 打到「只存未落盘增量的 buffer」上 —— 删错了对象。
//!
//! 这里只做一件事：给定当前 app 与输入框实时全文，返回**净编辑片段 `(removed_mid, added_mid)`**。
//! 纯逻辑、无锁、不读盘、不联网、无新依赖；同一份代码供 macOS AX 与 Windows UIA 调用并做单测。

/// 去掉零宽 / BOM 不可见字符（富文本空框常返回 `"\ufeff\n…"`）。
pub fn strip_invisibles(s: &str) -> String {
    s.chars()
        .filter(|c| *c != '\u{feff}' && *c != '\u{200b}' && *c != '\u{200c}')
        .collect()
}

/// 已知富文本空态占位（宿主把提示语直接放进 AXValue，而 `AXPlaceholderValue` 为空）。
/// 先做精确/特征判断，覆盖实测中反复出现的 AI 输入框占位文案；不碰正常句子。
pub fn is_placeholder_text(value: &str, ax_placeholder: Option<&str>) -> bool {
    let v = strip_invisibles(value);
    let t = v.trim();
    if t.is_empty() {
        return true;
    }
    if let Some(ph) = ax_placeholder {
        let p = strip_invisibles(ph);
        let p = p.trim();
        if !p.is_empty() && t == p {
            return true;
        }
    }
    // 实测 WorkBuddy / 豆包输入框空态占位（含前后换行）
    if t.contains("今天帮你做些什么") && t.contains("@") {
        return true;
    }
    if t.contains("发消息或创建任务") && (t.contains("使用技能") || t.contains("添加资料")) {
        return true;
    }
    if t == "搜索或输入网址" {
        return true;
    }
    // 豆包等语音输入框占位文案本身自带省略号（如「发消息或按住空格说话...」），不是用户输入内容。
    if t.starts_with("发消息") && t.contains("说话") && t.chars().count() <= 32 {
        return true;
    }
    false
}

#[derive(Default, Debug)]
pub struct ComposerDelta {
    last_app: String,
    seen: String,
    primed: bool,
}

impl ComposerDelta {
    pub fn reset(&mut self) {
        self.last_app.clear();
        self.seen.clear();
        self.primed = false;
    }

    /// 输入当前 app 与清洗后的正文（调用方先用 `is_placeholder_text` 判空则传 `""`）。
    /// 返回 `Some((removed_mid, added_mid))`（均非全空）供增量入缓冲；`None` 表示无新增。
    pub fn feed(&mut self, app: &str, value: &str) -> Option<(String, String)> {
        if app != self.last_app {
            self.last_app = app.to_string();
            self.seen.clear();
            self.primed = false;
        }
        let v = strip_invisibles(value);
        let v = v.trim_matches(|c: char| c == '\u{feff}' || c == '\u{200b}').to_string();
        if v.is_empty() {
            // 空框/刚发送清空：基线就是空框（primed = true），后续出现的文字全是新增。
            self.primed = true;
            self.seen.clear();
            return None;
        }
        if !self.primed {
            // 刚切入该 app 时框内已有长草稿 → 记基线不重发；短文本（<6 字，如「好的」）不当草稿吞。
            self.primed = true;
            self.seen = v.clone();
            if v.chars().count() < 6 {
                return Some((String::new(), v));
            }
            return None;
        }
        if self.seen.is_empty() {
            // 已知空框 → 新文本全部属于新增（语音第一句）。
            let out = v.chars().take(20_000).collect::<String>();
            self.seen = v;
            return Some((String::new(), out));
        }

        let prev_chars: Vec<char> = self.seen.chars().collect();
        let next_chars: Vec<char> = v.chars().collect();

        // 大篇幅跳变（如光标跳到文档另一段、整页替换）→ 重置基线，不采整屏正文。
        if next_chars.len() > 2000 {
            let lcp = char_lcp(&prev_chars, &next_chars);
            if lcp < prev_chars.len() / 4 {
                self.seen = v;
                return None;
            }
        }

        // LCP（前缀）+ LCS（后缀，不与前缀重叠）→ 定位实际改动的中段。
        let max_pre = prev_chars.len().min(next_chars.len());
        let mut pre = 0;
        while pre < max_pre && prev_chars[pre] == next_chars[pre] {
            pre += 1;
        }
        let max_suf = (prev_chars.len() - pre).min(next_chars.len() - pre);
        let mut suf = 0;
        while suf < max_suf
            && prev_chars[prev_chars.len() - 1 - suf] == next_chars[next_chars.len() - 1 - suf]
        {
            suf += 1;
        }
        self.seen = v;

        let removed: String = prev_chars[pre..prev_chars.len() - suf].iter().collect();
        let added: String = next_chars[pre..next_chars.len() - suf]
            .iter()
            .take(20_000)
            .collect();
        if added.is_empty() {
            // 纯删除不产新文本（删除计数由键盘 Backspace 通道负责）。
            return None;
        }
        Some((removed, added))
    }
}


/// 判断一段输入框增量是否已由键盘通道输入（近 3 秒内的键盘字符窗口包含它）。
/// 键盘逐字母敲 `'l'`、`'l'` 时增量都是 `'l'`，键盘已记 → AX 增量跳过；
/// 而语音上屏时说话期间没有按键（窗口为空或过期）→ 返回 false → 全量采集。
pub fn is_already_typed_by_keyboard(key_chars: &str, added: &str) -> bool {
    let t = added.trim();
    !t.is_empty() && key_chars.contains(t)
}

/// 把一次净增量合入未落盘缓冲（`existing`），返回 `Some(新缓冲)` 或 `None`（重复/无效跳过）。
/// 注意：单字增量（如键盘逐字母、逐字上屏「好」）是合法的，**不能**用 `is_agent_noise_text`
/// 过滤（它会把 1 字字符串当按钮噪声丢掉）。
pub fn merge_into_buffer(existing: &str, added: &str, removed: &str) -> Option<String> {
    let trim_chars = |c: char| c == '\u{feff}' || c == '\u{200b}' || c == '\n' || c == '\r';
    let add = added.trim_matches(trim_chars);
    if add.trim().is_empty() {
        return None;
    }
    let mut base = existing.to_string();
    let rem = removed.trim_matches(trim_chars);
    if rem.is_empty() {
        // 纯追加：100% 是新增字
        base.push_str(add);
        return Some(base);
    }
    if base.ends_with(rem) {
        // 听写改写「当前刚输入的末尾字」：在未落盘缓冲里精准替换，不重发旧句
        base.truncate(base.len() - rem.len());
        base.push_str(add);
        return Some(base);
    }
    // 被替换的旧字已落盘（或非尾部重排差集）：绝不再把整段当新内容 emit（防重复刷屏/错位）。
    None
}

fn char_lcp(a: &[char], b: &[char]) -> usize {
    a.iter().zip(b.iter()).take_while(|(x, y)| x == y).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_box_then_voice_is_captured_not_swallowed() {
        let mut d = ComposerDelta::default();
        // 刚切进 WorkBuddy，框里有一段旧草稿 → 基线跳过
        assert!(d.feed("WorkBuddy", "这是一段之前留下的长草稿内容").is_none());
        // 用户发出去（框变空）→ 下一段语音不能再被吞！
        assert!(d.feed("WorkBuddy", "").is_none());
        let (_, add) = d.feed("WorkBuddy", "我网络应该是正常的啊").unwrap();
        assert_eq!(add, "我网络应该是正常的啊");
        // 关键回归：清空后说的下一段与上一段有公共前缀（如都以「语音」开头）也必须一字不丢
        assert!(d.feed("WorkBuddy", "").is_none());
        let (_, add2) = d.feed("WorkBuddy", "我们的语音输入方案很好").unwrap();
        assert_eq!(add2, "我们的语音输入方案很好");
    }

    #[test]
    fn brand_new_empty_box_first_voice_is_captured() {
        // 全新 app 首次读到的是空框 → primed 后紧接的非空也是新增（不能因为 primed 把第一句吞掉）
        let mut d = ComposerDelta::default();
        assert!(d.feed("WorkBuddy", "").is_none());
        let (_, add) = d.feed("WorkBuddy", "第一段话").unwrap();
        assert_eq!(add, "第一段话");
    }

    #[test]
    fn streaming_dictation_only_emits_added_suffix_no_duplicate() {
        let mut d = ComposerDelta::default();
        assert!(d.feed("WorkBuddy", "").is_none());
        let (_, a1) = d.feed("WorkBuddy", "我觉得语音").unwrap();
        let (_, a2) = d.feed("WorkBuddy", "我觉得语音输入很好").unwrap();
        assert_eq!(format!("{a1}{a2}"), "我觉得语音输入很好");
        // 框内内容不变 → 无重复
        assert!(d.feed("WorkBuddy", "我觉得语音输入很好").is_none());
    }

    #[test]
    fn dictation_mid_correction_replaces_only_changed_tail() {
        let mut d = ComposerDelta::default();
        d.feed("WorkBuddy", "").unwrap_or_default();
        d.feed("WorkBuddy", "完全没有识别到");
        // 听写把「识别到」修正为「适配到」
        let (removed, added) = d.feed("WorkBuddy", "完全没有适配到").unwrap();
        assert_eq!(removed, "识别");
        assert_eq!(added, "适配");
    }

    #[test]
    fn placeholder_never_enters_state() {
        assert!(is_placeholder_text("\u{feff}\n今天帮你做些什么？@ 添加上下文，/调用技能与指令", Some("")));
        assert!(is_placeholder_text("发消息或创建任务... / 使用技能 @ 添加资料", None));
        assert!(is_placeholder_text("发消息或按住空格说话...", Some("")));
        assert!(is_placeholder_text("搜索或输入网址", Some("搜索或输入网址")));
        assert!(!is_placeholder_text("今天帮我把这段话记下来", Some("")));
    }

    #[test]
    fn merge_supports_per_char_english_and_voice() {
        // 键盘逐字母（单字）累加 → 不能被单字噪声规则吞掉
        let mut buf = String::new();
        for ch in ["h", "e", "l", "l", "o"] {
            if let Some(next) = merge_into_buffer(&buf, ch, "") {
                buf = next;
            }
        }
        assert_eq!(buf, "hello");
        // 连续打两个相同汉字或字母是正常新增，不在这里按字符串后缀误杀
        let twice = merge_into_buffer("好", "好", "").unwrap();
        assert_eq!(twice, "好好");
        // 语音整段在英文后追加 → 正常拼接
        let merged = merge_into_buffer(&buf, " 你好", "").unwrap();
        assert_eq!(merged, "hello 你好");
        // 听写尾部改字：已入未落盘缓冲的「识别到」被替换为「适配」
        let base = merge_into_buffer("", "完全没有识别到", "").unwrap();
        let fixed = merge_into_buffer(&base, "适配", "识别到").unwrap();
        assert_eq!(fixed, "完全没有适配");
        // 改的字已经落盘（不在未落盘缓冲尾部）→ 丢弃重排差集，绝不重复 emit 已记录内容
        let already_flushed = "";
        assert!(merge_into_buffer(already_flushed, "适配到并且附加117字", "旧输入").is_none());
    }

    #[test]
    fn short_voice_after_switch_not_swallowed_as_draft() {
        let mut d = ComposerDelta::default();
        let (_, add) = d.feed("WorkBuddy", "好的").unwrap();
        assert_eq!(add, "好的");
    }

    #[test]
    fn keyboard_window_dedup_separates_typing_from_voice() {
        // 键盘刚敲完 "hello"：AX 报逐字母增量 → 全部判为键盘已记（含连续 'l'）
        assert!(is_already_typed_by_keyboard("hel", "l"));
        assert!(is_already_typed_by_keyboard("hello", "hello"));
        // 用户松开键盘开始语音说新句子 → 不在近期键盘字符中 → 采集
        assert!(!is_already_typed_by_keyboard("hello", "你好世界"));
        assert!(!is_already_typed_by_keyboard("", "hello"));
    }

    #[test]
    fn pure_deletion_emits_nothing_but_updates_seen() {
        let mut d = ComposerDelta::default();
        d.feed("WorkBuddy", "");
        d.feed("WorkBuddy", "一二三四五");
        // 删掉尾部三个字 → 不产新文本，但 seen 更新；随后再输入从「一二」后继续
        assert!(d.feed("WorkBuddy", "一二").is_none());
        let (rm, add) = d.feed("WorkBuddy", "一二再写一句").unwrap();
        assert!(rm.is_empty());
        assert_eq!(add, "再写一句");
    }

    #[test]
    fn app_switch_baseline_then_new_speech_kept() {
        let mut d = ComposerDelta::default();
        d.feed("WorkBuddy", "工作窗口已有草稿");
        // 切去别的 app（非输入框）→ 重置
        assert!(d.feed("Clash Verge", "").is_none());
        d.reset();
        // 回到 WorkBuddy 框里还有草稿 → 作为基线跳过
        assert!(d.feed("WorkBuddy", "工作窗口已有草稿").is_none());
        // 接着说新话 → 只增量新说的
        let (rm, add) = d.feed("WorkBuddy", "工作窗口已有草稿，换了个节点").unwrap();
        assert!(rm.is_empty());
        assert_eq!(add, "，换了个节点");
    }

    /// 端到端管线集成测试：ComposerDelta.feed → merge_into_buffer（模拟 3s idle flush 定期落盘）
    /// 覆盖语音流式追加、末尾听写改字、发送清空后说同前缀新段 —— 最终拼接必须与原文一字不差。
    #[test]
    fn full_pipeline_voice_session_exact_text() {
        let mut d = ComposerDelta::default();
        let mut buf = String::new();
        let mut disk = String::new();
        let feed = |d: &mut ComposerDelta, app: &str, text: &str, do_flush: bool,
                            buf: &mut String, disk: &mut String| {
            if let Some((rem, add)) = d.feed(app, text) {
                if let Some(next) = merge_into_buffer(buf, &add, &rem) {
                    *buf = next;
                }
            }
            if do_flush {
                disk.push_str(buf);
                buf.clear();
            }
        };

        // 空框开始说话 → 流式追加 → 尾字改词 → 落盘
        feed(&mut d, "WorkBuddy", "", false, &mut buf, &mut disk);
        feed(&mut d, "WorkBuddy", "语音输入测试甲段内容完整保留", false, &mut buf, &mut disk);
        feed(&mut d, "WorkBuddy", "语音输入测试甲段内容完整保留下来", true, &mut buf, &mut disk);
        // 发送清空（空框）→ 说一段与上段同前缀的新话 → 落盘
        feed(&mut d, "WorkBuddy", "", false, &mut buf, &mut disk);
        feed(&mut d, "WorkBuddy", "语音输入测试丙段清空后完整保留", true, &mut buf, &mut disk);
        // placeholder 出现不应污染也不落盘
        assert!(is_placeholder_text("\u{feff}\n今天帮你做些什么？@ 添加上下文", Some("")));

        let expected = "语音输入测试甲段内容完整保留下来语音输入测试丙段清空后完整保留";
        assert_eq!(format!("{disk}{buf}"), expected);
    }
}
