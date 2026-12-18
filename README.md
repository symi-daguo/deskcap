# DeskCap

[![build](https://github.com/symi-daguo/deskcap/actions/workflows/build.yml/badge.svg)](https://github.com/symi-daguo/deskcap/actions/workflows/build.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows-lightgrey.svg)](#平台支持)

**DeskCap 1.0.4** · macOS 拼音输入法 **DeskCapIME 1.0.2**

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
| macOS | **正式版** | 采集 + `DeskCapIME` 输入法；CI 构建 + Developer ID 签名 + Apple 公证 |
| Windows x64 | **正式版** | 仅采集；无输入法（Windows 输入法需 TSF COM DLL，未实现） |
| Linux | **暂不支持** | 代码保留部分适配分支，但**未验证、不提供安装包、CI 不构建** |

---

## 快速开始

**推荐：直接下载构建好的安装包，不用自己编译。**

- **正式版**：[Releases](https://github.com/symi-daguo/deskcap/releases)
  （打 tag 时由 CI 自动发布：macOS `.dmg` · Windows `-setup.exe` · 输入法 `DeskCapIME.zip`）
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

> 正式 Release 的 macOS 包由维护者 CI 走 **Developer ID 签名 + Apple 公证**（双击即可安装）。
> 如果你从 Actions 下载的是未配证书的构建（ad-hoc 签名），首次打开被拦截时：右键 → 打开，
> 或在「系统设置 → 隐私与安全性」点「仍要打开」。

### Windows 安装

下载 `DeskCap_<版本>_x64-setup.exe`，双击安装。SmartScreen 提示时选「更多信息 → 仍要运行」。
状态与日志在 `%APPDATA%\DeskCap\logs\deskcap.log`（勿把 token 贴到公开处）。

---

## 使用（API）

采集端在本机监听 `8765` 端口：

| 端点 | 说明 |
|---|---|
| `GET /health` | 健康检查（无需令牌） |
| `GET /status` | 运行状态（含 `mem_mb` / `mem_peak_mb` / 权限 / 采集计数） |
| `GET /knowledge/day/summary?date=YYYY-MM-DD` | 当天摘要（智能体首选） |
| `GET /knowledge/day?date=YYYY-MM-DD` | 当天正文（仅在摘要有内容时拉） |
| `POST /ime/commit` | 输入法上屏汉字提交 |

访问需 `Authorization: Bearer <个人令牌>`；令牌在「DeskCap 设置 → 接入」查看，**每台机器不同，勿混用**。

```bash
# 读取今天的摘要
curl -H "Authorization: Bearer $TOKEN" \
  "http://127.0.0.1:8765/knowledge/day/summary?date=$(date +%Y-%m-%d)"
```

局域网部署、防火墙放行（TCP 8765）与安全细则见 `SECURITY.md` 与 `docs/mac-ops.md`。

---

## 数据与隐私

| 项 | 说明 |
|---|---|
| 数据位置（macOS） | `~/Library/Application Support/DeskCap/`（`days/` 日账、`sessions/` 会话、`logs/` 日志） |
| 数据位置（Windows） | `%APPDATA%\DeskCap\` |
| 网络 | **仅本机 / 局域网**：API 绑定 `0.0.0.0:8765`（Bearer 鉴权）；无云上传、无遥测 |
| 排除 | 支付 / 密码窗口默认跳过；截图像素默认关闭（`screenshot_interval_secs=0`） |
| 写入 | 日账与会话均为 **append-only**，不反复重写同一文件 |
| 保留 | `retention_days=14`、`max_disk_mb=1024`；后台维护**每 6 小时自动清理**（超限先删最旧 session，再删最旧日账） |
| 令牌 | `dc_` + UUID v4，文件权限 0600；比较为 constant-time |

---

## 资源占用与长期运行

实测（macOS，运行 7.5 小时，活动监视器口径 `phys_footprint`）：

| 项 | 实测 |
|---|---|
| DeskCap 内存 | 约 **35–100 MB**（`/status` 自报 `mem_mb`，峰值记录在 `mem_peak_mb`） |
| DeskCapIME 内存 | 约 **15–40 MB** |
| CPU | 空闲时 0.0%–0.5% |
| 磁盘（30 天后） | 日账 + 会话约 **50–80 MB**（上限 1024 MB，占 < 8%）；日志轮转上限 3 MB |
| 日志 | 单文件 2 MB 轮转；错误日志只保留可定位的问题（`lag input_worker`） |

- 磁盘维护：`retention_days` / `max_disk_mb` 由**唯一后台线程** `deskcap-maint` 执行（启动 60 秒后首次、之后每 6 小时），
  日志可 `grep 'maintenance auto:'` 核对。
- 输入线程有界：微信 AX 汉字恢复走**独立后台线程 + 150ms 有界等待**，超时退回拼音 buffer，
  不再拖住 `input_worker`（30 天日志：`lag input_worker` max 从 9631ms 降至 < 500ms）。
- 1.0.4 收敛：合并重复维护线程（曾 5s/30min 与 60s/6h 两套并存）；`/status` 单次 `proc_pid_rusage`
  同时取当前/峰值内存；LAN IP 30 秒缓存；输入法列表守护先 `defaults read` 快查（缺失才起修复脚本）。

---

## 输入法：设计与开源对标

`DeskCapIME` 的引擎是 **librime（Rime 中州韵）**，与主流开源 macOS 输入法
**鼠须管 Squirrel**、**fcitx5-macos** 同核；自研部分是 IMK 前端（候选框、译词、上屏钩子）。

| 方案 | 内核 | 特点 | 我们为何这样选 |
|---|---|---|---|
| 鼠须管 Squirrel | Rime | 最成熟、社区最大 | 设为主要对标；但无法把「上屏汉字」发给 DeskCap 日账 |
| fcitx5-macos | fcitx5 + Rime 插件 | 功能多、可配置强 | 同样无法接入日账，且进程更重 |
| **DeskCapIME** | **librime** | IMK 原生前端 + `POST /ime/commit` | 保留 Rime 全部词库/方案能力，同时把上屏汉字写入本地日账 |

- 输入法自身性能：`ime.log` 写入改**异步串行队列**（不在输入主线程做 open/write/close）；
  候选框定位**自适应探测**（同宿主连续 3 次 `firstRect` 失败后直接走 `attributes`，省 2 次跨进程 IPC）。
- 大多数场景仍可直接用系统拼音（DeskCap 通过 EventTap + AX 采拼音）；要 100% 汉字精准时切到「DeskCap拼音」。

**2026-12 上游对标**（详表见 `docs/mac-ops.md`）：
[WindInput 清风](https://github.com/huanfeng/WindInput)（~2k★，Rust 跨平台，GPL-3.0）、
[MSIME 水杉](https://github.com/metasequoiaime/msime)（~1.7k★，GPL-3.0，PRIVACY 逐条可核对）、
[ds-input](https://github.com/madeye/ds-input)（LLM 整句拼音，MIT）、
[KeyCastr](https://github.com/keycastr/keycastr) / [Keyty](https://github.com/keytyapp/Keyty)（按键可视化）。
结论：**内核不替换**（GPL-3.0 与 MIT 分发不兼容，且无 Agent 日账接口；LLM 方案要上传输入内容，违背 local_only），
只吸收「轻量」与「隐私逐条可核对」——落点见 `SECURITY.md` 数据流向核对表与 1.0.4 资源收敛。

---

## 开发与构建

**要求**：Node **>= 24**、pnpm 11、Rust stable（1.8x+）、macOS 需 Xcode Command Line Tools。

```bash
pnpm install
pnpm tauri build --bundles app && bash scripts/install-macos.sh   # 构建桌面端并安装（Developer ID）
cargo check --manifest-path src-tauri/Cargo.toml
cargo test  --manifest-path src-tauri/Cargo.toml                   # 34 个单测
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
| Windows | 源图只有圆角 logo、**外沿透明**；[Microsoft](https://learn.microsoft.com/en-us/windows/win32/uxguide/vis-icons) 32-bit alpha ICO；Tauri `pnpm tauri icon` |
| macOS | [Apple HIG](https://developer.apple.com/design/human-interface-guidelines/app-icons)：`icon-mac.png` 不透明全铺，系统裁圆角 |

Win 改图标后需卸载 + 删除桌面旧快捷方式 + 重装。

---

## 测试与质量

- Rust 单测 **34 个**（日账、隐私脱敏、IME 解析、配置、内存自报、LAN IP 缓存、路径穿越防护等）
- 前端 `tsc --noEmit` 通过；Vite 构建通过
- `scripts/rime-type-test.sh`：输入法快速验收
- 审查历史：`docs/mac-ops.md`、`docs/archive/`

---

## 开源合规与许可

- 本项目自研代码以 **MIT** 许可发布（见 `LICENSE`）。
- 其中 Rime 数据与运行时为 **LGPL-3.0**（`luna_pinyin.*`、`pinyin.yaml`、`essay.txt` 等），
  必须随包分发其许可全文；完整第三方清单与 LGPL 合规措施见 `THIRD-PARTY-NOTICES.md`，许可原文在 `licenses/`。
- 文档与代码均经过脱敏（无个人姓名、Team ID、内网地址、密钥）。

---

## 贡献 · 安全 · 支持

- 贡献指南：[CONTRIBUTING.md](CONTRIBUTING.md)
- 安全问题请按 [SECURITY.md](SECURITY.md) 私下报告，勿公开提 issue
- 运维与合规真源：`docs/mac-ops.md` · 输入法说明：`macos-ime/README.md` · 变更记录：`docs/archive/`
