# AI Agent Progressive Code Understanding Guide

## Project — DeskCap **1.0.4** / DeskCapIME **1.0.2** (macOS + Windows 正式；Linux 暂不适配)

1. Prefer skill text **copied from DeskCap Agent tab** (built-in, collapsed by default)
2. Hermes bot：`BASE=http://<员工局域网IP>:8765` + 该员工自己的 Bearer token（勿混用他人 token）
3. `/health`（可无 token）→ `/status` → **`/knowledge/day/summary?date=`** → 仅正文时 `/knowledge/day`（**`data.text`**）
4. **Never** ingest per-event `mouse_click` streams; counts live in summary only
5. Dedupe / redact / WeChat pinyin → agent DB only; never echo API token; never mutate DeskCap
6. Pinyin≠100% 可译；英文勿当拼音；微信拼音须**时间窗整段**猜（非单条）；错字/半截/噪声见 Skill「拼音 / 英文 / 错字解读」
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
- **中文精准（已发）**：`POST /ime/commit` + Mac IMK **DeskCapIME 0.6.55**（候选框贴字跟随；候选译词 `GlossaryLanguage`（默认 `off`）；多字词组恒压单字；fresh input 永远高亮 displayed[0]；0 偏移 placement + `applyRect` 严格 clamp；50pt 重试阈值抗 Chromium IPC 抖动；fuzzy/简拼/纠错走上游 pinyin.yaml；FrequencyTracker debounce+LRU+flush；`ime-active` 防双记；schema `_schema_version` 自动 reseed）。✅ 0.6.53 已真机验证（三轮用户实切反馈全修：回车语义/单字 441+词组 272/设置页开关/工作台日期与视窗自动跟随/tray 白色细体/备份空文件自愈）（回车=上屏原始字母恢复 mac 官方语义 / 词表扩至 166 词组「我是→I am」/ 设置页补译词开关；编译+签名+装机+采集全通）。证据见 `docs/mac-verify-0.6.47.md` 文末。**候选框交互观感仍需肉眼确认**（切换输入法必须人工操作，沙箱无法代替）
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
- **产品原则（2026-09）**：默认**不强制切换**客户输入法（习惯优先 → EventTap 拼音 + AX）；微信等要近 100% 汉字需用户切到 **DeskCap拼音**（已随包分发，非「后期再做」）。DeskCap.app `ime-list` 只维护启用列表，**不抢**当前输入源
- **多端构建（CI，唯一构建入口）**：`.github/workflows/build.yml` — **macOS + Windows 两端**编译 + **上传安装包 artifact** + **打 tag `v*` 自动发 Release**。产物：macOS(dmg) / Windows(nsis) / IME(zip)。**Linux 不参与构建。**签名：默认 ad-hoc；配置 **5 个** secrets（`APPLE_CERTIFICATE_P12` / `APPLE_CERTIFICATE_PASSWORD` / `APPLE_ID` / `APPLE_TEAM_ID` / `APPLE_APP_PASSWORD`）后自动走 Developer ID + 公证（已实测：dmg `stapler validate` 通过、Gatekeeper `Notarized Developer ID`）。**本地不再作为分发构建入口**（仅开发自测）。CI 首跑抓到过 Windows 端真编译 bug（`typing_buffer_snapshot` 从未实现）——`#[cfg(target_os)]` 分模块必须各平台真编译
- **第三方许可**：见 `THIRD-PARTY-NOTICES.md` + `licenses/`。`luna_pinyin.*`/`pinyin.yaml`/`essay.txt`/`punctuation.yaml`/`symbols.yaml` 与派生文件 `deskcap_pinyin.schema.yaml` 为 **LGPL-3.0**；**自建代码 MIT**（LICENSE）；rime 数据运行时加载，不静态嵌入
- **1.0.2 性能修复**：微信 AX 汉字恢复加**熔断** —— 单次 AX IPC 调用不可取消，微信 AX 服务无响应时一次卡 19.9 秒（本机日志 `stage=budget_exhausted ms=19937`、`lag input_worker` p99=3596ms/max=23283ms）。250ms 遍历预算管不了单次调用，故改为「慢一次就冷却 60 秒」，冷却期内退化为拼音 buffer（既有 best-effort 降级）。日志 grep `wechat ax_cooldown=`
- **1.0.3 输入路径修复**：`recover_chinese_before_send` 改为**后台常驻线程 + 150ms 有界等待**（超过直接退拼音 buffer），把微信/企微的 AX↔OCR 恢复移出 `input_worker`；30 天日志 `lag input_worker` p50=236ms / p99=3010ms / max=9631ms → 修复后应 ≤150ms×N。删除死代码 `recent_keydown` / `LAST_KEYDOWN_MS` / `Engine::import_day`。
- **1.0.4 审查修复（2026-12-18）**：① 合并重复后台维护线程 —— 唯一调度在 `engine::bootstrap` 的 `deskcap-maint`（启动 60s 首跑 + 每 6h；删除 lib.rs 重复的 60s/6h 线程与旧 5s/30min 全量扫描）；`maintenance` 超限清理不再每删一个就重算 `dir_size`（O(n²) 扫盘）。② `/status` 内存改**单次** `proc_pid_rusage`（当前+峰值一起取）；LAN IP 30s 缓存（不再每 2.5s 建 UDP socket）。③ `wechat-recover` 常驻线程 `catch_unwind` + `parking_lot::Mutex`（AX FFI panic 不再让汉字恢复永久降级）。④ OCR 临时截图独占创建 `0600`（此前 `cropped.save` 落成 0644，聊天画面同机可读）；release 构建不再编入构建机绝对路径（`CARGO_MANIFEST_DIR` 仅 debug；`build.rs` 不再注入 `DESKCAP_WECHAT_OCR` 绝对路径，改运行时相对查找）。⑤ `ime_keepalive` 先 `defaults read` 快路径（缺失才起 python3 修复脚本，不再每 90s 起一次解释器）。⑥ 前端：App 版本占位不再写死 `1.0.19`；CSS 过渡/`:focus-visible`/`prefers-reduced-motion`/滚动条。⑦ TypeScript 7.0.2 → **7.1.2**（其余依赖已最新，见 `docs/mac-ops.md` 2026-12-18 核对表）。
- **1.0.3 依赖**：tauri 2.13.1 / xcap 0.10.1 / parking_lot 0.13 / dirs 7 / uiautomation 0.26 / arboard 3.7.0 / tauri-plugin-autostart 2.7.0；npm @tauri-apps/api 2.13.0 / CLI 2.13.1 / react 19.3.1 / vite 8.4.4 / TS **7.1.2** / plugin-autostart 2.7.0；CI + package.json engines Node **>=24**。
- **1.0.1 IME 输入路径**：`IMELog.write` 改异步串行队列（不在输入主线程 open/write/close/stat）；候选框定位自适应：同宿主连续 3 次 `firstRect` 失败后直接 `attributes(0)`（本机 527/527 次都落 attrs，省 2 次跨进程 IPC）；`macos-ime/Info.plist` 1.0.1 build 2。
- **实测基线（2026-11-02，1.0.1）**：DeskCap 独占物理 **86 MB**（峰值 112 MB，3h 不增长，CPU 0.2%）；IME 28 MB；`/ime/commit` 200 @4.5 ms，无 token/错 token 均 401。**`/status` 现已自报 `mem_mb` / `mem_peak_mb`**，口径同活动监视器；`vmmap` 的 RESIDENT 736MB 含共享系统库、VIRTUAL 393GB 是地址预留，都不是真实占用（详见 `docs/mac-ops.md` 内存口径章节）
- Mac 安装：**`pnpm tauri build --bundles app && bash scripts/install-macos.sh`**（**优先 Developer ID**；**禁止** ad-hoc）。权限异常跑 **`bash scripts/fix-macos-tcc.sh`**。IME：`bash macos-ime/scripts/build-and-install.sh` → `notarize-ime.sh` → ditto 仅 `/Library/Input Methods`
- 安全细则见 `SECURITY.md`（LAN HTTP + 防火墙）
- Mac 运维/合规/IME/OTA：**唯一真源** `docs/mac-ops.md`（**验收先跑 `scripts/rime-type-test.sh`**）；根目录旧 `macos-ops.md` 已删
- IME：`macos-ime/README.md`；当前 **1.0.2**（候选框贴字跟随 + 候选译词 + 多字恒压单字 + 首个候选始终高亮 + fuzzy/简拼/纠错 + 热词 96 + 习惯学习稳定；品牌「亖」；`ime-active` 去重）。审计真源 `macos-ime/PONYTAIL-AUDIT-2026-10-02.md`（最新）+ `macos-ime/PONYTAIL-AUDIT-2026-09-29.md`（根目录 `PONYTAIL-AUDIT.md` 已标取代）
- **IME 仅 macOS**：IMK `.app` 装 `/Library/Input Methods/`，**Windows 无法安装**（Win 需 TSF COM DLL，仓库内无）。Win 上 DeskCap 只做**采集**，不做输入法
- `releases/`：macOS **1.0.4** dmg 为当前版；Windows exe 跟随 CI 构建；旧版由 Release 页保留。当前源码/本机 **1.0.4** + IME **1.0.2**
- macOS 菜单栏：DeskCap / 输入法图标均为「**亖**」
- 中控台布局对齐数字人工作台（顶栏 + 横向页签）；主题在顶栏「跟随系统」按钮；色板深 `#0e1014` / 浅 `#f5f7fa`。全屏时实时流与日账列表按可视高度填满，不固定条数提前翻页
- **本机 OS：** macOS **27**；菜单栏工作区约 **22pt**


## Icons（官方链路，勿手搓）

- Win 源图：`icon-masters/icon-win.png` / `app-icon.png` = **圆角 logo，外沿透明**（抠掉外围直角底板；透明像素 RGB 必须为 0；并放大到约 92% 画布）
- 生成：`python3 scripts/gen-icons.py` → **`pnpm tauri icon`** + 同步 `public/favicon.png`（ICO 含 16/24/32/48/64/256，**32px 层在第一**）
- macOS Dock：`icon-masters/icon-mac.png` → `icon.icns` 不透明全铺（系统裁圆角）
- 应用内：`src/assets/symi-mark.png` 勿为系统图标改
- Win 改图标后：**卸载 + 删旧桌面快捷方式 + 重装**；必要时清 IconCache
