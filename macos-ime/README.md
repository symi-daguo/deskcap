# DeskCap IME (macOS InputMethodKit + librime)

Captures **committed text** (`insertText`) → `POST /ime/commit` to DeskCap.

## Current (1.0.3)

> **1.0.3（2026-12-25，随 DeskCap 1.0.5）**：
> - **词频学习不反复擦盘**：`FrequencyTracker` 加脏标记 —— 旧实现每次 `hide()`（每次上屏）无条件原子重写
>   `deskcap_freq.json`（~50 KB）；现在只有 `record()` 改过计数才写盘，无变化 0 写盘
> - **候选热路径性能**：`rank()` 只查当前 5 个候选的计数（旧实现每键整表复制最多 10,000 项字典）；
>   `Bridge.send` 读 `agent.token` 移到后台队列（不再在主线程读盘）
> - **日志降噪与零全文重写**：定位/翻页/候选刷新日志走 `IMELog.debug`（默认关，`IMEDebugLog=true` 开启，主线程零字符串拼接）；
>   超 512 KB 改 O(1) rename 为 `ime.log.1`（旧实现每 256 KB 整文件重写）；时间戳加 `MM-dd` 日期前缀；目录 0700 / 文件 0600
> - **候选 UI（对标 Squirrel / MSIME 独立实现）**：选中项改 label 圆角胶囊（去字符级荧光笔底色）；支持点 `‹` 上一页 / `∨` 下一页
>   （修「最后一页仍显示 ∨」）；修正屏幕底部翻转几何（`setFrameTopLeftPoint` 的 y 是面板顶，旧翻转把面板压在文字上），
>   并用会话最大面板高度防翻页上下跳动
> - **译词开关真生效**：修复 `Glossary.cachedLanguage` 永久缓存导致设置页切换译词语言不生效的问题（改 2s TTL，几秒内生效）
> - **合规与版本**：`distribution_version` 跟随 bundle 版本（不再写死 "0.6"）；安装包 `Contents/Resources/` 随附 LICENSE / THIRD-PARTY-NOTICES / licenses

> **1.0.2（2026-12-18，随 DeskCap 1.0.4）**：版本号与 `Info.plist`（1.0.2 / build 3）对齐发布；
> 输入法当时无行为改动（注：1.0.3 起已更新实现）。配套的 DeskCap 侧修复：`ime_keepalive` 改 `defaults read` 快路径
> （列表已在时不再每 90s 起 python3）、OCR 临时截图 `0600`、`wechat-recover` 线程 panic 兜底。

> **1.0.1（2026-12-16）性能修复**：
> - `IMELog.write` 改为**异步串行队列**（之前每次日志都在输入主线程上 open/write/close/stat；候选框定位每键打 3~5 条 probe/place 日志）
> - 候选框定位**自适应探测**：同宿主连续 3 次 `firstRect(caret/marked)` 失败后直接走 `attributes(0)`（本机 527/527 次都命中 attrs，省 2 次跨进程 IPC/键）
> - 配合 DeskCap 1.0.3 的 `recover_chinese_before_send` 150ms 有界等待，聊天应用里输入不再被 AX 卡住
>
> 0.6.48 fixes（macOS 27 真机编译验证后）：
> - **[P0]** 选中项的译词补`backgroundColor` —— 修前是「蓝底之外的白字」
>   （对比度约 1.3:1，远低于 WCAG AA 的 4.5:1，实质读不出来）。现整块高亮，
>   与 macOS 27 系统拼音一致
> - **[P1]** 面板宽度上限 960 → **1600pt** —— 译词让每条候选多一行，
>   `min(960, fittingSize)` 会把第 3 条以后的候选截出可视区，且 `candRects`
>   仍按未截断布局缓存，导致点击命中区与可见区错位
> - **[P1]** `Glossary` 缓存 `GlossaryLanguage` —— `lookup` 每键调 9 次，
>   修前每键都同步读 `UserDefaults` + `fileExists`，是输入延迟的常见来源
> - **[P2]** 词表规模上限 **50 000 条**（约 3–5 MB）—— 修前无上限，
>   用户塞大词库会一路读进内存。超出时跳过整个文件并打日志
>
> 0.6.47 新增：**候选译词**（gloss）—— 候选词下方显示目标语言释义。
> `Glossary.swift` 独立实现，**未引入任何第三方 GPL 源码或词表数据**；
> 交互思路（候选旁一条释义 / 一次一种语言 / 未命中不显示）取自公开通行做法。
> **默认关闭**（`GlossaryLanguage=off`），需显式开启：
> ```sh
> defaults write com.office.deskcap.inputmethod.symi GlossaryLanguage -string en
> ```
> 词表 `rime-data/glossary.en.tsv`（240 单字 + 115 词组）由 `scripts/gen-glossary.py`
> 生成；用户目录 `~/Library/Application Support/DeskCap/rime/glossary.en.tsv`
> **优先生效且不会被重新打包覆盖** —— 扩充词表无需改代码。
> 查找两级：整词精确命中 → 逐字 ` · ` 合成（任一字查不到则不显示，宁缺毋滥）。
> 支持任意 `glossary.<lang>.tsv`（`ja` / `es` / …），换一个文件名即可切换语言。

> 0.6.46 fixes: 删 0.6.45 的窗口高度半阈值 heuristic flip（`hostWindow(of:)` 返 nil 时仍把 top-left 当 bottom-left 用 → 候选框永在屏幕左上角），改为 同类 IMK 输入法 式**纯信任 host `attributes(...)`** + `NSScreen.screens.contains` 兜底 + `applyRect` 严格 clamp；30ms 重试阈值 20pt → **50pt**（抗 Chromium IPC 同步抖动）。

> 0.6.45 fixes: `makeScreenRect` / `hostWindow(of:)` 引入；phraseBoost 与 preedit 音节数**解耦** —— 只要候选 ≥2 字恒得 `+1_000_000`，多字永远压单字（修「tingxia 输给单字听」）。

> 0.6.41 起：首个候选永远高亮（fresh input → display[0]）+ placement 0 偏移 + fuzzy 走上游 `pinyin.yaml` + FrequencyTracker debounce+LRU+flush + schema `_schema_version` 自动 reseed。详 `IME-FIX-2026-09-27.md` 和 `PONYTAIL-AUDIT-2026-09-29.md`

> ✅ **0.6.48 已真机验证**（2026-10-14）：Developer ID 签名有效、装机 0.6.48/build 69、译词 `GlossaryLanguage=en` 生效、采集四级 API + `/ime/commit` 汉字落库全通。证据见 `docs/mac-verify-0.6.47.md` 文末。**候选框交互观感仍待肉眼确认**。

审计（历史，已归档）：`docs/archive/PONYTAIL-AUDIT-2026-10-02.md` 与 `docs/archive/PONYTAIL-AUDIT-2026-09-29.md`。

## 历史快照 (0.6.29)

| Feature | Status |
|---------|--------|
| 候选条 | 组词末尾**正下方**；Electron 顶左 Y 自动择优；开头 rect 则右移 X |
| 图标 | 「**亖**」 |
| 去重 | `ime-active` + `/ime/commit` |
| Developer ID + 公证 | 是 |

运维：`docs/mac-ops.md`。

## Install

```bash
bash macos-ime/scripts/build-and-install.sh && bash macos-ime/scripts/notarize-ime.sh
osascript -e 'do shell script "rm -rf \"/Library/Input Methods/DeskCapIME.app\" && ditto \"macos-ime/build/DeskCapIME.app\" \"/Library/Input Methods/DeskCapIME.app\"" with administrator privileges'
```
