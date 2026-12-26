# AI Agent Progressive Code Understanding Guide

## Project — DeskCap **1.0.8** / DeskCapIME **1.0.3** (macOS + Windows 正式；Linux 暂不适配)

1. Prefer skill text **copied from DeskCap Agent tab** (built-in, collapsed by default)
2. 外部智能体（Agent）接入：`BASE=http://<员工局域网IP>:8765` + 该员工自己的 Bearer token（勿混用他人 token）
3. `/health`（可无 token）→ `/status` → **`/knowledge/day/summary?date=`** → 仅正文时 `/knowledge/day`（**`data.text`**）
4. **Never** ingest per-event `mouse_click` streams; counts live in summary only
5. Dedupe / redact / WeChat pinyin → agent DB only; never echo API token; never mutate DeskCap
6. Pinyin 不保证可译；英文勿当拼音；微信拼音须**时间窗整段**猜（非单条）；错字/半截/噪声见 Skill「拼音 / 英文 / 错字解读」
7. Agent API bind **`0.0.0.0`**（LAN）；`local_only`=无云上传；防火墙放行 TCP 8765

## Capture notes

- Day detail API = text only; UI timeline may still show clicks
- Retention: `retention_days` + `max_disk_mb` on sessions **and** day JSONL。**1.0.2 起后台自动跑**：启动 60s 后首次 + 每 6 小时一次（此前只挂前端按钮，不点就不清理，与承诺不符）；日志 grep `maintenance auto:`
- macOS 菜单栏：**亖** title only；Windows 托盘：圆角 SYMI 图标（Linux 分支保留但未验证）
- Token: `dc_` + UUID v4
- Accessibility / TCC 引导仅 macOS；Windows 端 UI 隐藏（Linux 分支保留但未验证）
- **Linux 暂不适配**：代码保留部分适配分支（cfg 条件编译），但**未验证、不提供安装包、CI 不构建**。上游 `libspa`/pipewire ABI 不匹配未解决，不承诺可用。
- 预期占用：内存约百兆级（含 WebView2）；磁盘默认上限 1GB，超限自动删最旧 session/日账
- **打字/IME（诚实）**：微信/企微在 Mac+Win 常见为**拼音拉丁**（OS 钩子看不到上屏汉字）。**正确路径：DeskCap 输入法**在 `insertText` 采汉字（见 `docs/ime-capture.md`），不是采微信框。过渡期仍保留 EventTap 拼音流水线。
- **中文上屏直采（已发）**：`POST /ime/commit` + Mac IMK **DeskCapIME 1.0.3**（候选框贴字跟随；候选译词 `GlossaryLanguage`（默认 `off`）；多字词组恒压单字；fresh input 固定高亮 displayed[0]；0 偏移 placement + `applyRect` 严格 clamp；50pt 重试阈值抗 Chromium IPC 抖动；fuzzy/简拼/纠错走上游 pinyin.yaml；FrequencyTracker debounce+LRU+flush；`ime-active` 防双记；schema `_schema_version` 自动 reseed）。✅ 0.6.53 已真机验证（三轮用户实切反馈全修：回车语义/单字 441+词组 272/设置页开关/工作台日期与视窗自动跟随/tray 白色细体/备份空文件自愈）（回车=上屏原始字母恢复 mac 官方语义 / 词表扩至 166 词组「我是→I am」/ 设置页补译词开关；编译+签名+装机+采集全通）。证据见 `docs/archive/mac-verify-0.6.47.md` 文末。**候选框交互观感仍需肉眼确认**（切换输入法必须人工操作，沙箱无法代替）
- **并非全操作**：无逐条点击流、默认无截图像素；支付/密码/本窗排除。Agent 先 summary 再拉正文
- **Win × 某些 Electron 编辑器**：标为**已知弱项、不承诺**（Chromium 钩子/UIA 限制）。Win 验收以微信/记事本等为准；详见 `docs/windows-capture.md`
- **Win 输入实现**：`WH_KEYBOARD_LL` + 键轮询回退 + Raw Input/按键轮询点按（**无** `WH_MOUSE_LL`）；钩子/轮询只入队，业务在 worker
- **Win 卡顿排查日志**：`%APPDATA%\DeskCap\logs\deskcap.log`。心跳含 `kb_poll=` / `mouse=` / `keydown=`（详见 `docs/windows-capture.md`）
- **单实例**：同时只允许一个 DeskCap（macOS / Windows 已验证）；再次启动会聚焦已有窗口并退出第二进程（避免双钩子 / 心跳交替）
- **UI「跳过」**：当前前台在排除名单（DeskCap **应用名/路径** / 支付 / 密码窗）。看 DeskCap 本窗时跳过正常。**不会**因 某些 Electron 编辑器 标题含文件夹名 `deskcap` 而跳过
- **Win 排障**：本机 `Get-Content %APPDATA%\DeskCap\logs\deskcap.log -Tail 100` + `/status`（勿贴 token）。详见 Skill「导出日志给研发」
- **紧急恢复**：Mac 键鼠死锁时 `kill -9` DeskCap；Win 任务管理器结束进程。勿依赖「暂停采集」（钩子可能仍在）
- **已知崩溃（已修 1.0.15）**：2026-09-10 17:25 `deskcap-clipboard` 读剪贴板时 NSPasteboard ObjC 异常 → SIGABRT 整进程退出；现已 `@catch` 吞掉，不再拖垮采集
- **日账/会话写盘**：JSONL 批量 flush（~0.4–0.5s）；停止采集 / 退出 / Agent 读当天前会 flush。import 前先 flush，避免丢缓冲。写失败打日志并重开 sink。读侧跳过坏行。`kill -9` 仍可能丢最后一批未 flush 行（设计取舍：不全量 fsync）
- **产品原则（2026-09）**：默认**不强制切换**客户输入法（习惯优先 → EventTap 拼音 + AX）；微信等要直接拿到上屏汉字需用户切到 **DeskCap拼音**（已随包分发，非「后期再做」）。DeskCap.app `ime-list` 只维护启用列表，**不抢**当前输入源
- **多端构建（CI，统一构建入口）**：`.github/workflows/build.yml` — **macOS（`macos-15` arm64，避开 `macos-latest` 挤兑；禁用已退役的 `macos-13`）+ Windows（`windows-latest`）**编译 + **上传安装包 artifact** + **打 tag `v*` 自动发 Release**。产物：macOS(dmg) / Windows(nsis) / IME(zip)。**Linux 不参与构建。**签名：默认 ad-hoc；配置 **5 个** secrets（`APPLE_CERTIFICATE_P12` / `APPLE_CERTIFICATE_PASSWORD` / `APPLE_ID` / `APPLE_TEAM_ID` / `APPLE_APP_PASSWORD`）后才走 Developer ID + 公证（**当前仓库未配 Apple Secrets，v1.0.7 CI 产物实测 `Signature=adhoc`、`stapler validate` 无票据**，Release 说明不得声称已公证）。**本地不再作为分发构建入口**（仅开发自测）。CI 首跑抓到过 Windows 端真编译 bug（`typing_buffer_snapshot` 从未实现）——`#[cfg(target_os)]` 分模块必须各平台真编译
- **第三方许可**：见 `THIRD-PARTY-NOTICES.md` + `licenses/`。`luna_pinyin.*`/`pinyin.yaml`/`essay.txt`/`punctuation.yaml`/`symbols.yaml` 与派生文件 `deskcap_pinyin.schema.yaml` 为 **LGPL-3.0**；**自建代码 MIT**（LICENSE）；rime 数据运行时加载，不静态嵌入
- **1.0.2 性能修复**：微信 AX 汉字恢复加**熔断** —— 单次 AX IPC 调用不可取消，微信 AX 服务无响应时一次卡 19.9 秒（本机日志 `stage=budget_exhausted ms=19937`、`lag input_worker` p99=3596ms/max=23283ms）。250ms 遍历预算管不了单次调用，故改为「慢一次就冷却 60 秒」，冷却期内退化为拼音 buffer（既有 best-effort 降级）。日志 grep `wechat ax_cooldown=`
- **1.0.3 输入路径修复**：`recover_chinese_before_send` 改为**后台常驻线程 + 150ms 有界等待**（超过直接退拼音 buffer），把微信/企微的 AX↔OCR 恢复移出 `input_worker`；30 天日志 `lag input_worker` p50=236ms / p99=3010ms / max=9631ms → 修复后应 ≤150ms×N。删除死代码 `recent_keydown` / `LAST_KEYDOWN_MS` / `Engine::import_day`。
- **1.0.4 审查修复（2026-12-18）**：① 合并重复后台维护线程 —— 统一调度在 `engine::bootstrap` 的 `deskcap-maint`（启动 60s 首跑 + 每 6h；删除 lib.rs 重复的 60s/6h 线程与旧 5s/30min 全量扫描）；`maintenance` 超限清理不再每删一个就重算 `dir_size`（O(n²) 扫盘）。② `/status` 内存改**单次** `proc_pid_rusage`（当前+峰值一起取）；LAN IP 30s 缓存（不再每 2.5s 建 UDP socket）。③ `wechat-recover` 常驻线程 `catch_unwind` + `parking_lot::Mutex`（AX FFI panic 不再让汉字恢复永久降级）。④ OCR 临时截图独占创建 `0600`（此前 `cropped.save` 落成 0644，聊天画面同机可读）；release 构建不再编入构建机绝对路径（`CARGO_MANIFEST_DIR` 仅 debug；`build.rs` 不再注入 `DESKCAP_WECHAT_OCR` 绝对路径，改运行时相对查找）。⑤ `ime_keepalive` 先 `defaults read` 快路径（缺失才起 python3 修复脚本，不再每 90s 起一次解释器）。⑥ 前端：App 版本占位不再写死 `1.0.19`；CSS 过渡/`:focus-visible`/`prefers-reduced-motion`/滚动条。⑦ TypeScript 7.0.2 → **7.1.2**（其余依赖已最新，见 `docs/mac-ops.md` 2026-12-18 核对表）。
- **1.0.5 审查修复（2026-12-25，ponytail-audit + PUA）**：① **lag input_worker 根因修复** —— 1.0.3 只把 `recover_chinese_before_send` 搬进后台 150ms，但 `emit_typing_segment → upgrade_chat_typing_from_ax → recover_chinese_on_send` 这条兜底路径仍在输入线程**同步**跑两次 deep AX + `sleep(80ms)` + OCR 子进程 `.output()`（实测 12-22~12-25 ERROR 380+12 条、max 20.5s）；现已删除 `recover_chinese_on_send`，统一走后台 worker + 150ms 有界 + 熔断 + catch_unwind；且 `on_mouse_click`/`on_key_input` 只在缓冲有未落盘内容（`has_open_input`）时才做 pre_upgrade。② 日志降噪与权限：`logutil` 目录 0700 / 文件 0600（OpenOptions `.mode(0o600)`，启动修正旧文件权限）；新增 `logutil::info_throttled`，微信恢复 miss/budget_exhausted 日志 60s 节流。③ `/ime/commit` 的 `app`（≤200 字）/`source`（≤64 字）长度上限。④ 随包许可证合规：两个 app 的 `Contents/Resources/` 均随附 `LICENSE`、`THIRD-PARTY-NOTICES.md`、`licenses/`（`tauri.conf.json bundle.resources` + `macos-ime/scripts/build-and-install.sh`）；补 `licenses/BSD-3-Clause.txt`、`licenses/UNICODE-LICENSE.txt`（`glossary.en.tsv` 含 Unihan 数据，文档中原先「不含第三方词库」表述已更正）。⑤ 前端文案：译词「下方」改「后同行」、词表数不写死、截图提示「最小 60」。⑥ 依赖：xcap **0.11.0**、tokio **1.55.0**、uuid **1.30.0**、thiserror **2.0.24**、vite **8.4.6**、@vitejs/plugin-react **6.4.0**、vis-timeline **8.8.0**（均与上游 2026-12-25 最新核对，见 `docs/mac-ops.md` 依赖表）。**35 个单测通过、`cargo check --all-targets` 0 warnings。**
- **1.0.6 语音输入文字采集（2026-12-25）**：语音听写/语音输入经 `insertText` 插入输入框、不走键盘 KeyDown。方案 = **不跑麦克风 ASR 模型**（省数百 MB–GB 内存与麦克风权限），改用 AX / UIA 输入框文本增量：共用纯状态机 `text_delta::ComposerDelta`（区分长草稿基线 / 空框 / 纯追加 / 尾部改字，修旧 `prev.is_empty()` 吞首段、空 `AXValue` 触发 reset 吞段）；空 `AXValue` 对 editable role 返回 `Some("")`；非 chat 不再 `strip_ime_composing`（不剥英文开头）；`accept_value` 去裸 `n <= 800` 兜底（防非输入框文本混入）；placeholder 统一归空；`engine.ingest_observed_delta` 用近 3 秒 `recent_keys` 键盘字符窗口判重 + `merge_into_buffer`（只收纯追加和未落盘尾部改字，已落盘重排差集不重发）；删除 `last_emitted_typing` 前缀裁剪与 `defer_to_ax`（键盘全走键盘通道）；加焦点元素 `AXUIElementGetPid` 串窗校验；`uia_text.rs`（Windows）复用同一状态机。心跳含 `obs_chars=`。**45 个单测通过**。
- **1.0.7 数据完整性 + 点击只统计 + API/Skill 脱敏（2026-12-25）**：① **去省略/去截断**：工作台实时流与 `DayTimeline24` 详情去掉 `slice(0,80)` / `slice(0,140)+'…'`，完整换行显示全文（`white-space: pre-wrap`）；`text_delta` 截断 800→20000 字，`clipboard` 上限 8000→64000 字。② **鼠标单击默认只统计**：新增配置 `record_click_detail`（默认 `false`），单击只累加 `pending_clicks`，每 60s（`deskcap-flush` 线程）与 `stop()` 聚合写 `click_count`（`count` 字段，入 days/sessions 供统计、不进文本正文）；`record_click_detail=true` 才逐条写 `mouse_click`；`summary` 的 `mouse_click` 同时累加两种记录；实时流 UI 只显示 `typing`+`clipboard_*`；方向键不进正文。③ **API 安全与脱敏**：`/ime/commit` 用 `ConnectInfo` 强制 **loopback only**（LAN 403）；`/status` 去 `exe_path` 与 `current_app.path`、`segment_path`/`last_backup` 只给文件名；文本事件 API 出口跑 `privacy::redact_for_agent`（密钥 + 手机号 + 身份证 + **Luhn 校验银行卡**，不误伤普通长数字）；所有响应带 `privacy`（`secrets+pii_v1` + 规则清单 + `api_only` + `clicks_policy`），`/knowledge/day` 移除 `path_hint`。④ `skills/deskcap/SKILL.md` 写明 API-only、点击/方向键规则、`privacy` 字段说明与 Agent 二次脱敏 Python 正则代码。48 个单测通过。
- **1.0.8 对外代号清理与合规收尾（2026-12-26）**：`/knowledge` `usage` 与 `/config` `note` 响应字符串及 Agent 页 3 处 UI 标签去掉内部协作代号（改通用 Agent 表述）；公开文档与 Skill 同步清理；广告极限词改中性可验证表述；Release 由 CI 自动生成 `SHA256SUMS.txt`；许可写清「自研代码 MIT；Rime 词库 LGPL-3.0」并附版权署名与固定版本源码入口；IME 保持 1.0.3。
- **当前依赖基线（2026-12-25）**：tauri 2.13.1 / tauri-build 2.8.1 / xcap 0.11.0 / axum 0.8.9 / tokio 1.55.0 / parking_lot 0.13 / dirs 7 / uiautomation 0.26 / arboard 3.7.0 / uuid 1.30 / thiserror 2.0.24 / tauri-plugin-autostart 2.7.0；npm @tauri-apps/api 2.13.0 / CLI 2.13.1 / react 19.3.1 / vite **8.4.6** / @vitejs/plugin-react **6.4.0** / TS **7.1.2** / vis-timeline **8.8.0**；CI + package.json engines Node **>=24**（本机 v26.15.0，CI 24）。
- **1.0.1 IME 输入路径**：`IMELog.write` 改异步串行队列（不在输入主线程 open/write/close/stat）；候选框定位自适应：同宿主连续 3 次 `firstRect` 失败后直接 `attributes(0)`（本机 527/527 次都落 attrs，省 2 次跨进程 IPC）；`macos-ime/Info.plist` 1.0.1 build 2。
- **实测基线（2026-11-02，1.0.1）**：DeskCap 独占物理 **86 MB**（峰值 112 MB，3h 不增长，CPU 0.2%）；IME 28 MB；`/ime/commit` 200 @4.5 ms，无 token/错 token 均 401。**`/status` 现已自报 `mem_mb` / `mem_peak_mb`**，口径同活动监视器；`vmmap` 的 RESIDENT 736MB 含共享系统库、VIRTUAL 393GB 是地址预留，都不是真实占用（详见 `docs/mac-ops.md` 内存口径章节）
- Mac 安装：**`pnpm tauri build --bundles app && bash scripts/install-macos.sh`**（**优先 Developer ID**；**禁止** ad-hoc）。权限异常跑 **`bash scripts/fix-macos-tcc.sh`**。IME：`bash macos-ime/scripts/build-and-install.sh` → `notarize-ime.sh` → ditto 仅 `/Library/Input Methods`
- 安全细则见 `SECURITY.md`（LAN HTTP + 防火墙）
- Mac 运维/合规/IME/OTA：**主参考文档** `docs/mac-ops.md`（**验收先跑 `scripts/rime-type-test.sh`**）；根目录旧 `macos-ops.md` 已删
- **IME 1.0.3（2026-12-25）**：① 词频统计脏标记写入（旧 `hide()` 每次全量重写 `deskcap_freq.json` → 无变化 0 写盘）；② `rank()` 只查当前候选计数（不再每键复制 10K 字典）；③ `Bridge.send` 读 token 移后台队列（主线程不读盘）；④ `IMELog.debug`（`@autoclosure`，默认关）+ 超 512 KB O(1) rename 轮转 + `MM-dd` 日期时间戳；⑤ 选中态圆角胶囊 + 双向翻页 `‹`/`∨`（修最后一页仍显示 `∨`）+ 修正底部翻转几何（旧 `setFrameTopLeftPoint` 把 y 当底边用导致翻转盖字）+ 会话最大高度防翻页跳动；⑥ `Glossary` 语言缓存改 2s TTL（修设置页切译词语言不生效 —— 原 `invalidate()` 无人调用已删），词表文件内容改动仍需重启输入法加载；⑦ `distribution_version` 跟随 bundle 版本（不再硬编码 "0.6"）。
- IME：`macos-ime/README.md`；当前 **1.0.3**（`Info.plist` 1.0.3 build 4；候选贴字跟随 + 圆角选中 + 双向翻页 + 候选译词 + `ime-active` 去重）。历史审计归档在 `docs/archive/PONYTAIL-AUDIT-2026-10-02.md`、`docs/archive/PONYTAIL-AUDIT-2026-09-29.md`、`docs/archive/PONYTAIL-AUDIT.md`
- **IME 仅 macOS**：IMK `.app` 装 `/Library/Input Methods/`，**Windows 无法安装**（Win 需 TSF COM DLL，仓库内无）。Win 上 DeskCap 只做**采集**，不做输入法
- `releases/`：仓库不存安装包二进制（CI 产出）；macOS **1.0.5** dmg 与 Windows **1.0.5** exe 由 CI Release 发布。当前源码/本机 **1.0.7** + IME **1.0.3**
- macOS 菜单栏：DeskCap / 输入法图标均为「**亖**」
- 中控台布局对齐数字人工作台（顶栏 + 横向页签）；主题在顶栏「跟随系统」按钮；色板深 `#0e1014` / 浅 `#f5f7fa`。全屏时实时流与日账列表按可视高度填满，不固定条数提前翻页
- **本机 OS：** macOS **27**；菜单栏工作区约 **22pt**


## Icons（官方链路，勿手搓）

- Win 源图：`src-tauri/icon-masters/icon-win.png` / 根目录 `app-icon.png` = **圆角 logo，外沿透明**（抠掉外围直角底板；透明像素 RGB 必须为 0；并放大到约 92% 画布）
- 生成：`python3 scripts/gen-icons.py` → **`pnpm tauri icon`** + 同步 `public/favicon.png`（ICO 含 16/24/32/48/64/256，**32px 层在第一**）
- macOS Dock：`src-tauri/icon-masters/icon-mac.png` → `icon.icns` 不透明全铺（系统裁圆角）
- 应用内：`src/assets/symi-mark.png` 勿为系统图标改
- Win 改图标后：**卸载 + 删旧桌面快捷方式 + 重装**；必要时清 IconCache
