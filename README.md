# DeskCap

[![build](https://github.com/symi-daguo/deskcap/actions/workflows/build.yml/badge.svg)](https://github.com/symi-daguo/deskcap/actions/workflows/build.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows-lightgrey.svg)](#平台支持)

**DeskCap 1.0.8** · macOS 拼音输入法 **DeskCapIME 1.0.3**

> 1.0.8：清理 API `/knowledge`、`/config` 说明文案与 Agent 页界面标签中的内部代号，更新合规文案与自动校验清单（输入法保持 1.0.3 不变）。

本机办公采集与智能体知识沉淀工具。把本机的键盘输入、窗口焦点、粘贴记录成**本地日账**（JSONL，只追加不重写），
通过局域网 HTTP API 供智能体读取；macOS 另带一个基于 Rime（librime）的拼音输入法 `DeskCapIME`，上屏汉字直接进日账。

支持 **macOS**（采集 + 输入法）与 **Windows x64**（仅采集）；Linux 暂不适配。全部数据只存本机，**不联网、不上传云端**。

---

## 它做什么

- **采集**：本机键盘输入、窗口焦点、粘贴等事件 → 本地日账（JSONL，**只追加不重写**）
- **沉淀**：日账经 HTTP API 供智能体读取（先 `summary` 再拉正文），不产生逐条点击流
- **输入法**（macOS）：`DeskCapIME` —— 拼音输入、中文候选、候选英文释词、候选框贴字跟随
  - 走输入法路径可直接采到**上屏汉字**（`POST /ime/commit`），比系统事件钩子更准
  - 微信 / 企业微信等场景在系统输入法下通常只能拿到拼音拉丁，建议切到「DeskCap拼音」

### 架构

```
 键盘 / 鼠标 / 剪贴板            DeskCapIME（macOS）
        │                                   │ 上屏汉字
        ▼                                   ▼ POST /ime/commit
 EventTap（只入队）──► input_worker ──► 本地日账 JSONL（按天）
        │                                   │
        └── 窗口焦点 / 粘贴 ────────────────┤
                                            ▼
                          HTTP API :8765（Bearer 鉴权）
                          /health /status /knowledge/day[/summary]
                                            │
                                            ▼
                                   智能体 / 脚本（局域网）
```

---

## 平台支持

| 平台 | 状态 | 说明 |
|---|---|---|
| macOS | **正式版** | 采集 + `DeskCapIME` 输入法；CI（`macos-15` arm64）构建（签名方式取决于是否配置 Apple Secrets，见下） |
| Windows x64 | **正式版** | 仅采集；无输入法（Windows 输入法需 TSF COM DLL，未实现） |
| Linux | **暂不支持** | 代码保留部分适配分支，但**未验证、不提供安装包、CI 不构建** |

---

## 快速开始

**推荐：直接下载构建好的安装包，不用自己编译。**

- **在线宣传页与界面预览**：[https://www.cnsymi.cn/deskcap/](https://www.cnsymi.cn/deskcap/)
  （源码在仓库 `docs/showcase/`，纯静态页面，无外部脚本与第三方统计）
- **正式版**：[Releases](https://github.com/symi-daguo/deskcap/releases)
  （打 tag 时由 CI 自动发布：macOS `.dmg` · Windows `-setup.exe` · 输入法 `DeskCapIME.zip` 与校验清单 `SHA256SUMS.txt`）
- **最新提交的构建产物**：[Actions](https://github.com/symi-daguo/deskcap/actions)
  → 选一次成功的 run → 页面底部 `Artifacts` 下载（保留 30 天）

### macOS 安装

1. 下载 `DeskCap_<版本>_aarch64.dmg`，双击打开，把 `DeskCap.app` 拖进「应用程序」
2. 首次启动按系统提示到「系统设置 → 隐私与安全性」授权：
   - **辅助功能**（读取窗口/选中文本）
   - **输入监控**（监听键盘）
   - 权限异常时可运行 `bash scripts/fix-macos-tcc.sh` 排查
3. 输入法：下载 `DeskCapIME.zip`，解压后把 `DeskCapIME.app` 放到 `/Library/Input Methods/`（需管理员权限），
   然后到「系统设置 → 键盘 → 输入法」添加 **DeskCap拼音**
   - 或源码一键安装：`INSTALL_TO_SYSTEM=1 bash macos-ime/scripts/build-and-install.sh`
   - 首次激活后在菜单栏看到「亖」图标即正常
4. 验证运行：

```bash
curl http://127.0.0.1:8765/health          # 200
curl -H "Authorization: Bearer $(cat ~/Library/Application\ Support/DeskCap/agent.token)" \
     http://127.0.0.1:8765/status          # state / mem_mb / accessibility_ok ...
```

> **macOS 签名状态（如实说明）**：当前仓库未配置 Apple Developer Secrets，CI（Releases 与 Actions）
> 产出的 `.dmg` 与 `DeskCapIME.zip` 均为 **ad-hoc 签名（未公证）**。首次打开被 Gatekeeper 拦截时：
> 右键 →「打开」（或在「系统设置 → 隐私与安全性」点「仍要打开」），或在终端执行
> `xattr -cr /Applications/DeskCap.app`。若后续在仓库 Secrets 配齐 5 项 Apple 凭据
> （见 `releases/README.md`），CI 会自动切换为 **Developer ID 签名 + Apple 公证**。

### Windows 安装

下载 `DeskCap_<版本>_x64-setup.exe`，双击安装。SmartScreen 提示时选「更多信息 → 仍要运行」。
状态与日志在 `%APPDATA%\DeskCap\logs\deskcap.log`（勿把 token 贴到公开处）。

### 安装包完整性校验（SHA-256）

`v1.0.8` 对应的安装包资产为 `DeskCap_1.0.8_aarch64.dmg`、`DeskCap_1.0.8_x64-setup.exe`、`DeskCapIME.zip`（内含 DeskCapIME 1.0.3），
校验清单为同 Release 下的 [`SHA256SUMS.txt`](https://github.com/symi-daguo/deskcap/releases/download/v1.0.8/SHA256SUMS.txt)。
下载清单后与安装包放在同一目录执行：

```bash
# macOS / Linux（Linux 亦可用 sha256sum -c SHA256SUMS.txt）
shasum -a 256 -c SHA256SUMS.txt

# Windows PowerShell（对照 SHA256SUMS.txt 中的哈希值，不区分大小写）
(Get-FileHash .\DeskCap_1.0.8_x64-setup.exe -Algorithm SHA256).Hash.ToLower()
```

---

## 使用（API）

采集端在本机监听 `8765` 端口：

除 `/health` 外全部需要 `Authorization: Bearer <个人令牌>`；令牌在「DeskCap 设置 → 接入」查看，**每台机器不同，勿混用**。
除 `/ime/commit`（仅本机输入法上报上屏文本）外，所有接口**只读**，外部无法通过 HTTP 修改配置或启停采集。

| 端点 | 鉴权 | 说明 |
|---|---|---|
| `GET /health` | 无 | 健康检查与能力标志（含版本号，无正文内容） |
| `GET /status` | Bearer | 运行状态（`state` / `mem_mb` / `mem_peak_mb` / 权限 / 采集计数 / `sessions_bytes`） |
| `GET /events?limit=&since=` | Bearer | 最近文本事件增量（默认 50，上限 200） |
| `GET /knowledge?limit=&since=` | Bearer | 最近内存环文本（约 80 条，`limit` 上限 500） |
| `GET /knowledge/day/summary?date=YYYY-MM-DD` | Bearer | 当天聚合摘要（点击次数 / 应用排名 / 小时分布，无正文，建议优先读取） |
| `GET /knowledge/day?date=YYYY-MM-DD&since=&limit=` | Bearer | 当天正文（仅 `typing` + `clipboard_*`，不含点击流；`limit` 上限 2000） |
| `GET /days` | Bearer | 日账日期列表 |
| `GET /config` | Bearer | 公开配置（**不返回 token**） |
| `POST /ime/commit` | Bearer + **仅本机 loopback** | DeskCapIME 上屏文本上报（`text` 非空且 ≤2000 字；LAN 调用返回 403） |

所有响应都带 `privacy` 字段列出本次脱敏规则（`secrets+pii_v1`），`/knowledge/day` 只返回 `typing` 与 `clipboard_*` 文本（不含 `mouse_click` / `click_count`）。

```bash
# 读取今天的摘要
curl -H "Authorization: Bearer $TOKEN" \
  "http://127.0.0.1:8765/knowledge/day/summary?date=$(date +%Y-%m-%d)"
```

局域网部署、防火墙放行（TCP 8765）与安全细则见 `SECURITY.md` 与 `docs/mac-ops.md`。

---

## 目录结构

```
├── src/                          # 前端工作台（React 19 + TypeScript + Vite）
│   ├── App.tsx                   # 三页签主界面（工作台 / 设置 / Agent）与状态轮询
│   ├── DayTimeline24.tsx         # 24h 时间轴（vis-timeline）
│   ├── DayPickerPanel.tsx        # 日期选择面板（react-day-picker）
│   └── App.css                   # 深/浅色 token、布局与过渡动效
├── src-tauri/                    # Rust 采集端（Tauri 2）
│   ├── src/                      # engine（采集流水线）/ api（HTTP 服务）/ daybook（日账）/ writer（批量缓冲）
│   │                             # input_macos / input_windows（键鼠钩子）/ ax_text / uia_text / wechat_mac
│   │                             # privacy（密钥脱敏）/ maintenance（清理备份）/ meminfo / logutil / config
│   ├── Cargo.toml                # Rust 依赖与版本
│   ├── tauri.conf.json           # 窗口 / 打包 / 随包许可资源配置
│   ├── icons/                    # 应用与托盘图标
│   └── icon-masters/             # 图标源母版（icon-mac.png / icon-win.png）
├── macos-ime/                    # macOS 拼音输入法（Swift + InputMethodKit + librime）
│   ├── Sources/DeskCapIME/       # main / Controller / RimeEngine / CandidateWindow / Bridge / Glossary / IMELog
│   ├── rime-data/                # Rime 方案与词库（LGPL-3.0）+ 本地译词表
│   ├── Resources/                # 输入法图标
│   └── scripts/                  # 编译、签名、公证、装机脚本
├── scripts/                      # 桌面端装机、TCC 修复、图标生成脚本
├── skills/deskcap/               # 随应用内置给 Agent 复制的 Skill 文本（Agent 页签内可复制）
├── docs/                         # 运维、采集、输入法文档；showcase/ 为在线宣传页（HTML + SVG 示意图）；archive/ 为归档
├── licenses/                     # 第三方许可全文（LGPL/GPL/Apache-2.0/BSD-3-Clause/Unicode v3）
├── THIRD-PARTY-NOTICES.md        # 第三方组件、来源与许可清单
├── SECURITY.md                   # 安全模型与数据流向核对表
├── .node-version                 # Node 基线 24（与 CI node-version 一致；>=24）
└── .github/workflows/build.yml   # 统一分发构建入口（macOS dmg / Windows nsis / IME zip）
```

## 技术栈

| 层 | 选型与版本（2026-12-25 与上游核对） |
|---|---|
| 桌面外壳 | Tauri **2.13.1**（tauri-build 2.8.1），Rust stable（edition 2021），单实例 `tauri-plugin-single-instance` 2.5.5、自启动 `tauri-plugin-autostart` 2.7.0 |
| 采集与系统接口 | macOS：CGEventTap / Accessibility AX / Vision OCR（FFI 直调）；Windows：`WH_KEYBOARD_LL` + 键轮询回退 + Raw Input（无 `WH_MOUSE_LL`）+ `uiautomation` 0.26；窗口定位 `active-win-pos-rs` 0.11；截图 `xcap` 0.11.0（默认关闭）；剪贴板 `arboard` 3.7 |
| 存储与网络 | 本地 JSONL（`serde_json` 1.0 + 64 KB BufWriter，批量 flush，append-only）；HTTP `axum` 0.8.9 / `tokio` 1.55.0（仅监听 `:8765`，Bearer constant-time 鉴权） |
| 前端 | React **19.3.1**、TypeScript **7.1.2**、Vite **8.4.6**（@vitejs/plugin-react 6.4.0）、vis-timeline **8.8.0**、react-day-picker 10.0.3、date-fns 4.4.0 |
| 输入法（仅 macOS） | Swift + InputMethodKit（IMK）+ **librime**（动态链接 `.dylib`，BSD-3-Clause；Rime 词库数据 LGPL-3.0）+ 自研候选面板/词频/译词；译词补充数据 Unicode Unihan（Unicode License v3） |
| 构建与运行时 | Node **>=24**（本机 v26.15.0，CI 24）+ pnpm 11 + Rust stable + Xcode Command Line Tools；统一分发构建走 GitHub Actions（`.github/workflows/build.yml`） |

---

## 数据与隐私

| 项 | 说明 |
|---|---|
| 数据位置（macOS） | `~/Library/Application Support/DeskCap/`（`days/` 日账、`sessions/` 会话、`logs/` 日志） |
| 数据位置（Windows） | `%APPDATA%\DeskCap\` |
| 网络 | **仅本机 / 局域网**：API 绑定 `0.0.0.0:8765`（Bearer 鉴权）；无云上传、无遥测 |
| 排除 | 支付 / 密码窗口默认跳过；截图像素默认关闭（`screenshot_interval_secs=0`） |
| 写入 | 日账与会话均为 **append-only**，不反复重写同一文件 |
| 完整性（不截断） | 1.0.7 起 UI 工作台列表/详情**完整显示文本**（不加省略号截断）；文本增量上限放宽至 2 万字、剪贴板至 6.4 万字，正常语音与文本绝不截断 |
| 鼠标与按键 | **鼠标单击默认只统计次数**（每 60 秒/停止时聚合写 `click_count`，不存逐条点击流水；设置页可开「记录逐条点击明细」）；**方向键/修饰键不进正文**；实时流只显示文本 |
| 访问通道 | Agent **只允许经 HTTP API（Bearer）**只读调用；`/ime/commit` 仅限本机 `127.0.0.1` loopback（LAN 调用返回 **403**） |
| API 脱敏 | 响应自带 `privacy` 字段（`secrets+pii_v1` 规则清单）：已脱 token/密钥/密码/私钥/手机号/身份证/Luhn 银行卡，路径只给文件名；Agent 入库前须按 Skill 二次脱敏（内网 IP/邮箱/本机目录） |
| 保留 | `retention_days=14`、`max_disk_mb=1024`；后台维护**每 6 小时自动清理**（超限先删最旧 session，再删最旧日账） |
| 令牌 | `dc_` + UUID v4，文件权限 0600；比较为 constant-time；`/config` 与 `/health` 均不返回令牌 |
| 文件权限 | 数据目录与日志目录 `0700`；日账 / 会话 / 日志 / 备份文件 `0600` |
| 许可证随包 | 桌面与输入法 `.app/Contents/Resources/` 内含 `LICENSE`、`THIRD-PARTY-NOTICES.md`、`licenses/` 全文 |

---

## 资源占用与长期运行

实测（macOS，`/status` 自报 `phys_footprint` 口径与系统资源监视）：

| 项 | 实测 |
|---|---|
| DeskCap 内存 | 约 **33–70 MB**（`/status` 自报 `mem_mb`，峰值在 `mem_peak_mb`，长稳不线性增长） |
| DeskCapIME 内存 | 约 **13–40 MB**（RSS） |
| CPU | 空闲时约 0%–1%（进程级；避免把 `ps %cpu` 生命周期平均当瞬时值看） |
| 磁盘 | 日账 + 会话常态 **~35 MB**（上限 1024 MB，`retention_days=14`，超限自动删最旧） |
| 日志 | `deskcap.log` 单文件 2 MB rename 轮转（仅 `.1` 一份）；`ime.log` 512 KB rename 轮转（仅 `.1` 一份） |

- 磁盘维护：`retention_days` / `max_disk_mb` 由**单一后台维护线程** `deskcap-maint` 执行（启动 60 秒后首次、之后每 6 小时），
  日志可 `grep 'maintenance auto:'` 核对。
- **1.0.5 修复输入线程延迟根因**：此前 `emit_typing_segment` 的兜底恢复仍在输入线程**同步**调用无界
  `recover_chinese_on_send`（两次 deep AX + sleep + OCR 子进程等待），绕过了 1.0.3 的 150ms 后台等待。
  现已删除该无界函数，**所有**汉字恢复统一走后台线程 + 150ms 有界等待；且只在缓冲区内确有未落盘文本时才触发。
- **日志降噪与防擦写**：微信恢复 `miss`/`budget_exhausted` 日志改 60s 节流；IME 热路径定位日志默认关闭（`IMEDebugLog` 开启）；
  两份日志超限时都只做一次原子 `rename`（不全文重写）。IME 词频统计改脏标记写入（无新选词时 0 写盘）；
  IME 候选框排序不再每键整表复制字典。
- 1.0.4 收敛：`/status` 单次 `proc_pid_rusage` 同时取当前/峰值内存；LAN IP 30 秒缓存；输入法列表守护先 `defaults read` 快查。

---

## 输入法：设计与开源对标

`DeskCapIME` 的引擎是 **librime（Rime 中州韵）**，与主流开源 macOS 输入法
**鼠须管 Squirrel**、**fcitx5-macos** 同核；自研部分是 IMK 前端（候选框、译词、上屏钩子）。

| 方案 | 内核 | 特点 | 我们为何这样选 |
|---|---|---|---|
| 鼠须管 Squirrel | Rime | Rime 官方 macOS 前端之一，社区维护时间较长 | 设为主要对标；但无法把「上屏汉字」发给 DeskCap 日账 |
| fcitx5-macos | fcitx5 + Rime 插件 | 功能多、可配置强 | 同样无法接入日账，且进程更重 |
| **DeskCapIME** | **librime** | IMK 原生前端 + `POST /ime/commit` | 保留 Rime 全部词库/方案能力，同时把上屏汉字写入本地日账 |

- 输入法自身性能：`ime.log` 写入改**异步串行队列**（不在输入主线程做 open/write/close）；
  候选框定位**自适应探测**（同宿主连续 3 次 `firstRect` 失败后直接走 `attributes`，省 2 次跨进程 IPC）。
- 大多数场景仍可直接用系统拼音（DeskCap 通过 EventTap + AX 采拼音）；希望直接获取上屏汉字（减少拼音猜测）时，可切换到「DeskCap拼音」。

### 语音输入的文字采集（1.0.6 起，不开麦克风、不跑 ASR 模型）

- **原理**：macOS 听写、各 App 语音输入、输入法语音功能把话转成文字后是通过 `insertText` 插入输入框的，
  **不产生键盘 KeyDown**，所以键盘钩子天然看不到。但**输入框的文本确实变了** —— DeskCap 用
  **macOS Accessibility（AX）/ Windows UI Automation（UIA）读取输入框文本增量**拿到这些已转好的汉字。
- **为什么不用离线语音识别（whisper.cpp / sherpa-onnx）**：本地 ASR 要常驻麦克风权限，模型 + 推理占用数百 MB 到 GB 级内存、
  CPU 持续 10–30%，还会录进周围谈话与未上屏语音。语音输入的结果已经在输入框里，直接读文本增量内存增量 **≈ 0–1 MB**、CPU 空闲近 0、无需麦克风权限。
- **1.0.6 修复的历史问题**：
  - 旧逻辑 `prev` 为空时把首次读到的文本当「基线」跳过 → 清空输入框后说的第一段话被吞；`AXValue` 为空串被当成「读不到焦点」重置状态 → 下一段被当基线切头。
    现由共用状态机 `text_delta::ComposerDelta` 明确区分「长草稿基线 / 空框 / 纯追加 / 尾部改字」，**清空后第一段语音完整采集**。
  - 去掉非 chat 的 `strip_ime_composing`（会把中文开头的英文吃掉）；非输入框角色不再以 `n <= 800` 兜底采集（不再混入窗口标题、代理节点名等 UI 文本）。
  - 占位提示语（`AXPlaceholderValue` 及内置常见 AI 输入框占位）与空框统一视为 `""`，不入日账也不污染 diff。
  - 增量通过 `merge_into_buffer` 合入：只认纯追加或未落盘尾部改字（已落盘重排差集绝不重发），并用近 3 秒键盘字符窗口判重（键盘逐字/连续字照常由键盘通道记录，语音增量不与之重复）。
  - Windows 端 `uia_text.rs` 使用**同一状态机**（对 Win+H 语音输入同理生效）。观测指标：30s 心跳日志含 `obs_chars=`（非键盘增量累计字符数）。
- **已知边界**：说话发生在**非输入框焦点**（如切换节点、浏览网页时说的，话没有变成任何输入框文本）时，文本既没上屏也不属于键盘事件，纯文本采集不会记录；这部分需用户先切到目标输入框再说。纯语音识别原始音频不在本项目范围内。

**2026-12-25 上游对标**（详表见 `docs/mac-ops.md`）：
- [WindInput 清风](https://github.com/huanfeng/WindInput)：最新稳定 `v0.136.0`（2026-12-04），预发布 `v0.137.0-beta.2`（2026-12-23），Rust 跨平台，GPL-3.0。
- [MSIME 水杉](https://github.com/metasequoiaime/msime)：macOS `0.63.0`（main 2026-12-25 仍活跃），Windows `v0.9.0`（2026-12-24），GPL-3.0。
- [Squirrel 鼠须管](https://github.com/rime/squirrel)：最新稳定 tag `1.1.2`（2026-01-14），rolling `latest` 构建 2026-12-22 更新，GPL-3.0。
- 引擎库 [librime](https://github.com/rime/librime)：上游最新 release `1.19.0`（2026-12-19）；本机 Homebrew 打包为 1.17.0（动态链接原样分发）。

结论：**内核不替换**（上游均为 GPL-3.0，与 MIT 分发不兼容；WindInput/MSIME 无 Agent 日账接口）。
IME 1.0.3 吸收了上游的设计理念（**独立实现，未复制 GPL 代码**）：
Squirrel 的双向翻页（`canPageUp`/`canPageDown`）、MSIME 的翻页高度记忆（`flipDecisionHeight`，防翻页上下跳动），
并自研修正了底部翻转几何、选中态圆角胶囊与词频脏写。

---

## 开发与构建

**要求**：Node **>= 24**、pnpm 11、Rust stable（edition 2021；本机 1.99.1）、macOS 需 Xcode Command Line Tools。

```bash
pnpm install
pnpm tauri build --bundles app && bash scripts/install-macos.sh   # 构建桌面端并安装（Developer ID）
cargo check --manifest-path src-tauri/Cargo.toml
cargo test  --manifest-path src-tauri/Cargo.toml                   # 48 个单测
pnpm exec tsc --noEmit
bash macos-ime/scripts/build-and-install.sh                        # 构建输入法（含 swiftc typecheck）
```

- **统一构建走 CI**：`.github/workflows/build.yml` —— push 产出 artifact，打 tag `v*` 自动发 Release。
  CI 环境：Node 24、Rust stable、`pnpm install --frozen-lockfile`。
- 仓库**不含**安装包二进制（`.gitignore` 排除 `releases/*.dmg|*.exe`），产物由 CI 上传；详见 `releases/README.md`。
- 提交前自查清单见 `CONTRIBUTING.md`。

### 图标（官方链路，勿手搓）

```bash
python3 scripts/gen-icons.py   # 抠掉 Win 外围直角底板 → pnpm tauri icon + Mac HIG icns
```

| 平台 | 规范 |
|------|------|
| Windows | 源图（`src-tauri/icon-masters/icon-win.png` 或根 `app-icon.png`）只有圆角 logo、**外沿透明**；[Microsoft](https://learn.microsoft.com/en-us/windows/win32/uxguide/vis-icons) 32-bit alpha ICO；Tauri `pnpm tauri icon` |
| macOS | [Apple HIG](https://developer.apple.com/design/human-interface-guidelines/app-icons)：`src-tauri/icon-masters/icon-mac.png` 不透明全铺，系统裁圆角 |

Win 改图标后需卸载 + 删除桌面旧快捷方式 + 重装。

---

## 测试与质量

- Rust 单测 **48 个**（日账、密钥与 PII/Luhn 脱敏、IME 解析、配置与点击统计默认值、内存自报、LAN IP 缓存、日志节流、路径穿越防护、语音/文本增量状态机等）
- 前端 `tsc --noEmit` 通过；Vite 构建通过
- `scripts/rime-type-test.sh`：输入法快速验收
- 审查历史：`docs/mac-ops.md`、`docs/archive/`

---

## 开源合规与许可

**自研代码 MIT；Rime 词库 LGPL-3.0**（另含 Unicode License v3 释义数据、BSD-3-Clause / Apache-2.0 运行库，均按各自条款使用）。

- **自研代码 MIT**：桌面采集端与输入法前端自研代码按 [LICENSE](LICENSE)（MIT License）发布，免费使用、修改与再分发需保留原始版权声明。
- **Rime 词库 LGPL-3.0**：朙月拼音词典与方案（`luna_pinyin.dict.yaml` / `luna_pinyin.schema.yaml` / `pinyin.yaml`）、
  语料 `essay.txt`、标点与符号 `punctuation.yaml` / `symbols.yaml` 来自 Rime 上游并遵循 **LGPL-3.0**；
  派生方案 `deskcap_pinyin.schema.yaml` 按 **LGPL-3.0** 同许可分发。引擎 `librime` 本身为 **BSD-3-Clause**（未修改 `.dylib` 动态链接），
  不能将 librime 与词库数据混为一谈。
- **版权与许可声明（原样保留）**：词库源文件头部的原始署名与致谢信息未作删改，包括
  `Rime Developers <rime-devel@googlegroups.com>`、方案作者 `佛振 <chen.sst@gmail.com>` 及上游文件内列出的 CC-CEDICT、AOSP PinyinIME、Chewing 等参考来源说明；
  `librime` 版权为 `Copyright (c) 2014, RIME Developers`；候选英文释义补充数据版权为 `© Unicode, Inc.`（Unicode License v3）。
  许可全文（含 `LGPL-3.0.txt` 与 `GPL-3.0.txt`）随仓库 [`licenses/`](licenses/) 与各安装包 `Contents/Resources/licenses/` 一并分发。
- **完整源码入口（含 LGPL 对应源码）**：
  - 本仓库词库与方案源文件（YAML / TXT 即源码）：[`macos-ime/rime-data/`](https://github.com/symi-daguo/deskcap/tree/v1.0.8/macos-ime/rime-data)（`main` 最新见 [此处](https://github.com/symi-daguo/deskcap/tree/main/macos-ime/rime-data)）
  - 词库与释义生成、打包脚本：[`macos-ime/scripts/`](https://github.com/symi-daguo/deskcap/tree/v1.0.8/macos-ime/scripts)
  - 上游源码：[rime-luna-pinyin](https://github.com/rime/rime-luna-pinyin) · [rime-essay](https://github.com/rime/rime-essay) · [rime-prelude](https://github.com/rime/rime-prelude) · [librime](https://github.com/rime/librime)
  - 完整清单与修改说明：[`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md)
- **用户可替换**：IME 运行时从本地目录加载词库，不静态嵌入二进制；用户目录中的同名文件优先于安装包内置文件，可直接编辑替换。
- 文档与代码均经过脱敏（无个人姓名、Team ID、内网地址、密钥、本机卷路径）。

---

## 贡献 · 安全 · 支持

- 贡献指南：[CONTRIBUTING.md](CONTRIBUTING.md)
- 安全问题请按 [SECURITY.md](SECURITY.md) 私下报告，勿公开提 issue
- 运维与合规真源：`docs/mac-ops.md` · 输入法说明：`macos-ime/README.md` · 变更记录：`docs/archive/`
