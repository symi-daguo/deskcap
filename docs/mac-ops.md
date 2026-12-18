# Mac 运维与合规（DeskCap 1.0.4 + DeskCapIME 1.0.2）

目标 OS：**macOS 13+**；本机 **macOS 27** 已验证。

> 📋 **装机 / 发版前必读（历史验证记录）：** `docs/archive/mac-verify-0.6.47.md` —— 0.6.45 起的三轮改动
> 都**未在真机验证过**，那份是逐步验收清单（含版本确认、候选框回归、译词、词表不被覆盖）。

## 2026-09-24 审查（ponytail）

| 项 | 结论 |
|----|------|
| 造轮子 | 候选定位 = **IMK firstRect + setFrameTopLeftPoint**（官方/同类 IMK 输入法） |
| 技术栈 | Tauri **2.12.0** / tauri-build **2.7.0** / React **19.3** / Vite **8.3** / TS **7**；axum/tokio 最新 |
| 内存 | IME ≈ **28–46 MB**，DeskCap ≈ **72–120 MB** |
| 候选跟随 | **marked 末尾插入点** firstRect 优先，拼音变长即后移 |

**验收：** `bash scripts/rime-type-test.sh`；打 `woxuanze` 候选应跟拼音末尾下方。

## 当前版本

| 组件 | 版本 | 状态 |
|------|------|------|
| DeskCap.app | **1.0.4** | 菜单栏「**亖**」；全屏列表按高度填满再翻页 |
| DeskCapIME | **1.0.2** | **1.0.2**：随 DeskCap 1.0.4 发布（代码无音效/内存回归；`Info.plist` 1.0.2 build 3）。**1.0.1**：`IMELog.write` 异步串行队列 + 候选框定位自适应（连续 3 次 `firstRect` 失败改走 `attributes(0)`）。**1.0.0**：候选框贴字跟随 + 1.5 万条译词 + AX 预算 |（3s 请求超时 / 6s 资源超时）+ 失败重试 2 次（4xx 不重试）——修 DeskCap 重启期间 commit 丢失。**0.6.47**：新增**候选译词**（默认关闭，`GlossaryLanguage` 控制；`Glossary.swift` + `rime-data/glossary.<lang>.tsv`，`gen-glossary.py` 生成；用户目录词表不被重新打包覆盖）。**0.6.46**：删 0.6.45 的窗口高度半阈值 heuristic flip（fragile，且 `hostWindow(of:)` 返 nil 时仍把 top-left 当 bottom-left 用 → 候选框永在屏左上），改为 同类 IMK 输入法 式**纯信任 host `attributes(...)`** + `NSScreen.screens.contains` 兜底 + `applyRect` 严格 clamp；30ms 重试阈值 20pt → **50pt**（抗 Chromium IPC 同步抖动 5–15pt 亚像素抖动，20pt 每次都触发 re-place 导致「乱跑」）。**0.6.45**：`makeScreenRect`/`hostWindow(of:)` 引入；phraseBoost 与 preedit 音节数**解耦** —— 只要候选 ≥2 字恒得 `+1_000_000`，单字 `counts*100`，多字永远压单字。**0.6.44**：revert 0.6.43 的 `isWindowRelative` 假阳性。**0.6.41**：fresh input 永远高亮 `displayed[0]`。**0.6.40/0.6.39**：确定性 placement（无鼠标启发式）+ fuzzy/简拼/纠错走上游 `pinyin.yaml` + FrequencyTracker debounce+LRU+flush + schema `_schema_version` 自动 reseed |

## 候选条（0.6.47）

- 拼音落框 → 候选在**当前组词末尾正下方**（对齐系统拼音）
- `firstRect`：优先最后一字；候选列表 = `attributes(...)` + 三路 `firstRect(...)`，统一过 `makeScreenRect(_:from:)` —— 拿 host `NSWindow` 走 `convertPoint(toScreen:)`，**信任 host 为 bottom-left window 坐标**（HIG；Electron 系 host 返 top-left 是 host 的 bug，同类 IMK 输入法 同样救不了，靠 `applyRect` clamp 保证不飞出屏幕）
- 全拿不到 → `lastGoodRect`（同屏校验）→ 鼠标锚点；三者均无则不显示（宁可不显示也不乱飞）
- 排序：`FrequencyTracker.rank(_:)` —— 有任一多字候选时多字词组**恒定领先**（`+1_000_000`），单字 `counts*100` 仅在单字组内温和重排；同权重队内 rime 原序做 tiebreaker
- 采集：`ime_commit`；`ime-active` 防双记

> ⚠️ **0.6.45–0.6.54 已真机验证（0.6.55 = 连接韧性，仅 typecheck + 签名装机）**：仅 `swiftc` typecheck + arm64 真编译 + 未签名 `.app` build 通过，**未 codesign / 未装进 `/Library/Input Methods/`**。装机后需重跑下方验收。

**验收：** 切 DeskCap拼音，在 某些 Electron 编辑器 提交框打 `houxuan` → 候选应在下划线拼音正下方。

```bash
bash scripts/rime-type-test.sh
defaults read "/Library/Input Methods/DeskCapIME.app/Contents/Info" CFBundleShortVersionString  # 0.6.55
```

## 候选译词（0.6.47）

候选词**下方**显示一条目标语言释义，字号更小，是辅助信息，不会盖过要输入的文字。
**默认关闭**（不改任何配置时行为与 0.6.46 完全一致）。

```sh
# 开启英语译词（立即生效，无需重启 IME —— 候选刷新时实时读取）
defaults write com.office.deskcap.inputmethod.symi GlossaryLanguage -string en
# 关闭
defaults write com.office.deskcap.inputmethod.symi GlossaryLanguage -string off
```

**词表**（TSV，`词<TAB>释义`，`#` 为注释）：

| 位置 | 作用 |
|------|------|
| `Contents/Resources/rime-data/glossary.<lang>.tsv` | 随包种子，随 bundle 分发 |
| `~/Library/Application Support/DeskCap/rime/glossary.<lang>.tsv` | **用户词表，优先生效** |

`build-and-install.sh` **不会覆盖**用户目录里的 `glossary.*.tsv`（只缺失时种子），
所以自己扩充词表后重新打包也不会丢。

**改词表**：

```bash
# 改内置种子 → 改 macos-ime/scripts/gen-glossary.py 的 CHARS / WORDS，然后
python3 macos-ime/scripts/gen-glossary.py            # 重新生成
python3 macos-ime/scripts/gen-glossary.py --check    # 只校验（重复键 / 缺 TAB / 空值）
# 或直接手改用户目录那份 —— 生效最直接
```

**换语言**：放一份 `glossary.<lang>.tsv`（如 `glossary.ja.tsv`）并把
`GlossaryLanguage` 设成 `ja`。支持任意语言段，不需要改代码。

**查找规则**：整词精确命中 → 逐字 ` · ` 合成（`停下来` → `stop · come · down`），
任一字查不到就不显示 —— 宁缺毋滥。释义截断到 22 字符，单候选宽度上限 170pt。

**数据来源与许可**：内置种子是 DeskCap **自撰**的常用词释义（**441 单字 + 272 词组**，0.6.53/0.6.54 两轮扩充），
**不含任何第三方词库数据**，与 GPL 词库（如雾凇拼音、青简的 `qingjian-translate`）无关。

## 已知缺口

个别 App `firstRect` 仍飘时靠 `lastGoodRect` + 鼠标锚点回退（**不再回退窗框** —— 那正是 0.6.43 把面板推到屏幕顶部的假阳性分支）。添加列表偶发需 `force-enable-ime.sh`。

## 界面

中控台布局对齐数字人工作台：顶栏（标题 + 状态点 + **跟随系统** / 刷新 / 开始采集）+ 横向页签（工作台 / 设置 / Agent）。色板与 `console.py` 一致。主题按钮在**顶栏右侧**，点一下在「跟随系统 → 浅色 → 深色」间循环。

工作台实时流、日账事件列表按容器高度计算每页条数（全屏拉高就多显示，不再固定 8/12 条后底部留空再翻页）。切回工作台会重新测量。

## 合规

local_only；见 `SECURITY.md`。

## 2026-09-29 技术栈核对（npm registry + cargo 实测，非记忆）

| 包 | 本仓 | registry 最新 | 结论 |
|----|------|--------------|------|
| @tauri-apps/api | 2.12.0 | 2.12.0 | ✅ 最新 |
| @tauri-apps/cli | 2.12.0 | 2.12.0 | ✅ 最新 |
| @tauri-apps/plugin-autostart | 2.6.0 | 2.6.0 | ✅ 本轮升（was 2.5.1） |
| react / react-dom | 19.3.0 | 19.3.0 | ✅ 最新 |
| vite | 8.3.1 | 8.3.1 | ✅ 最新 |
| typescript | 7.0.2 | 7.0.2 | ✅ 最新 |
| @vitejs/plugin-react | 6.1.1 | 6.1.1 | ✅ 本轮升（was 4.6.0） |
| date-fns / vis-timeline / vis-data | 4.4.0 / 8.5.4 / 8.0.5 | 同 | ✅ 最新 |
| tauri (crate) | 2.12.0 | 3.0.0-**alpha.3** | ✅ **不动** —— 3 仍是 alpha，不追 |
| tauri-build | 2.7.0 | 2.x | ✅ 最新 |
| tauri-plugin-single-instance | 2.4.4 | 2.x | ✅ 最新 |
| librime (brew) | 1.17.0 | — | ✅ 最新 |
| rustc | 1.98.1 (2026-09-01) | — | ✅ |

**结论：全部为 2026-09 最新稳定版。** Tauri 3 处于 alpha，按「稳定优先」原则不采用。

---

## 输入法单实例与崩溃自愈（1.0.0）

### 为什么需要
`librime` 的用户词典是 LevelDB。**两个进程同时打开同一个 userdb 会段错误**
（`EXC_BAD_ACCESS`，栈顶 `LevelDb::Open` → `MetaFetch` → `Fetch`），
表现为输入法进程突然消失、切过去打不出字。

2026-10-21 12:54 就发生过一次：手动拉起一个实例、IMK 又拉起一个，
两进程抢锁 → SIGSEGV。

### 机制（`macos-ime/Sources/DeskCapIME/main.swift`）

| 阶段 | 行为 |
|---|---|
| 启动 | `flock(LOCK_EX \| LOCK_NB)` 抢 `~/Library/Application Support/DeskCap/.ime-instance.lock` |
| 抢到 | 正常加载 rime，锁持有到进程结束（不 close） |
| 抢不到 | **等 2 秒**（100ms × 20），给对方收尾时间 |
| 等不到 | **降级启动**：IMKServer 照常注册、英文数字照常透传，**不加载 rime** → 日志 `instance lock busy after 2s — starting WITHOUT rime (safe mode)` |

**绝不在抢不到锁时 `exit(0)`** —— IMK 不会重试已退出的 server，用户会彻底打不出字（0.6.66 的教训）。

### 崩溃自愈
`recoverFromBootLoop()`：同一分钟内启动第二次 ⇒ 上一次没活过一分钟 ⇒ 判定崩溃循环
⇒ 把 `luna_pinyin.userdb` / `deskcap_pinyin.userdb` **改名备份**（`.bak-<时间戳>`，
不删，可人工恢复）后重建空库。

代价是丢学习记录，换输入法能起来。崩溃循环的典型特征是三次启动都崩在同一处
（`UserDictionary::Load` → `LevelDb::Open`）。

### ⚠️ 不要手动 `open -a` 启动输入法

2026-10-21 实测：装机后为「确保起来」执行 `open -a "/Library/Input Methods/DeskCapIME.app"`，
结果**同时存在两个进程** —— 一个抢到锁（rime 正常），一个降级（`starting WITHOUT rime`）。
虽然防护生效没崩，但 IMK 若把按键路由给降级那个，用户就打不出中文。

**正确做法**：装完直接去「系统设置 → 键盘 → 输入法」切换，IMK 会自己拉起**一个**进程。
若已出现双进程，杀掉带 `safe mode` 日志的那个（`pgrep -x DeskCapIME` 后对比 PID）。

### 排查

```bash
# 单实例与降级记录
grep -E 'instance lock|safe mode' ~/Library/Application\ Support/DeskCap/logs/ime.log

# 是否有崩溃循环备份
ls -d ~/Library/Application\ Support/DeskCap/rime/*.userdb.bak-* 2>/dev/null

# 崩溃报告（IME）
ls -t ~/Library/Logs/DiagnosticReports/DeskCapIME-*.ips | head -3
```

### 正常水位（实测基线）

| 指标 | 正常值 |
|---|---|
| IME 内存 | 40–90 MB |
| IME CPU | **瞬时 0.0–0.5%**（`ps -o %cpu` 是生命周期平均，启动时摊入 rime 词典编译，会显示 10–20%，别被吓到） |
| DeskCap 内存 | 60–110 MB |
| DeskCap CPU | 0.2–1%（Vision OCR 首次初始化时会短暂升高） |


---

## 进程内存的三个口径（1.0.1 起自报）

同一份 `DeskCap.app` 在不同工具里显示三个差很大的数字，都真实，只是口径不同：

| 口径 | 1.0.1 实测 | 含义 |
|---|---|---|
| `ps -o rss` | **86 MB** | 独占物理页。活动监视器「内存」列显示的是这个 |
| `vmmap --summary` 的 RESIDENT | **736 MB** | 含 mmap 的共享系统库（`__TEXT` 512MB 是 WebKit/系统框架，多进程共享）|
| `vmmap` 的 VIRTUAL | **393 GB** | 虚拟地址空间预留，**不占物理**。所有 GUI 应用都这样 |

**判断内存是否异常，看第一个**（独占物理）。86 MB 对 Tauri + WebKit 是这个栈的下限；
Electron 做同样的事起步 300 MB+。

### 进程自报字段（1.0.1）

`GET /status` 新增两个字段，口径与活动监视器一致：

```json
{
  "mem_mb": 86,
  "mem_peak_mb": 112
}
```

- macOS 取 `proc_pid_rusage(RUSAGE_INFO_V4)` 的 `ri_phys_footprint` / `ri_lifetime_max_phys_footprint`
- Windows / Linux 返回 `null`（不猜、不编数字）
- 工作台顶栏会显示「内存 86MB」，不用再开活动监视器

### 长期运行基线（实测）

2026-11-02，连续运行 3 小时 8 分：

| 指标 | 值 |
|---|---|
| 独占物理 | 86 MB |
| 峰值 | 112 MB |
| 事件计数 | 970 |
| 会话文件 | 1154 个 / 25 MB |
| CPU | 0.2% |

内存不随时间线性增长 —— 事件缓冲有上限（`recent_cap` 80 条），日账走 BufWriter 落盘，
渲染层按页切片（`pageItems`），不存在无界累积。


---

## 后台维护与 AX 熔断（1.0.2）

### 磁盘回收原来不会自动跑

`run_maintenance`（按 `retention_days` 删旧 session、按 `max_disk_mb` 兜底）
此前**只挂在前端「清理」按钮上** —— 用户不点，它就永远不跑。本机实测：
14 天前的会话文件仍在（3 个），`deskcap.log` 里 0 条 maintenance 记录，
与 `AGENTS.md` 承诺的「超限自动删」不符。

1.0.2 起在 `setup` 里加后台线程：**启动 60 秒后跑一次，之后每 6 小时**。
日志：

```bash
grep 'maintenance auto:' ~/Library/Application\ Support/DeskCap/logs/deskcap.log
# maintenance auto: deleted_sessions=0 deleted_bytes=0 sessions_bytes=25100288 backup=Some("...")
```

### 微信 AX 汉字恢复的熔断

`recover_chinese_before_send` 跑在 `input_worker` 上，是同步阻塞的。
`snapshot_committed_text` 里有 250 ms 的**遍历预算**（`begin_ax_budget`），
但**单次 AX IPC 调用不可取消** —— 微信的 AX 服务无响应时，一次调用就卡住
输入线程 19.9 秒：

```
stage=budget_exhausted ms=19937     ← 250ms 预算在调用之后才检查
lag input_worker: p50=253ms p90=732ms p99=3596ms max=23283ms
```

1.0.2 加熔断：**单次超过 1 秒就冷却 60 秒**，冷却期内直接返回 `None`
（退化为拼音 buffer，这是既有 best-effort 设计里允许的降级）。

```bash
grep 'ax_cooldown' ~/Library/Application\ Support/DeskCap/logs/deskcap.log
# wechat ax_cooldown=60s last_ms=19937
```

### 判断输入线程是否健康

```bash
# lag 分布（p50 应 < 300ms，p99 不该上千）
grep -oE 'lag input_worker=[0-9]+ms' .../deskcap.log \
  | grep -oE '[0-9]+' | sort -n \
  | awk '{a[NR]=$1} END {printf "n=%d p50=%d p90=%d p99=%d max=%d\n", NR, a[int(NR*.5)], a[int(NR*.9)], a[int(NR*.99)], a[NR]}'
```


---

## 输入路径性能：有界等待（1.0.3 / IME 1.0.1）

### 问题

`wechat_mac::recover_chinese_before_send` 在 `input_worker` 上同步执行 AX 读屏 + OCR
（聊天应用的每次鼠标点击 / Enter 都会触发）。本机 30 天日志实测：

```
lag input_worker: p50=236ms  p90=767ms  p99=3010ms  max=9631ms
超 1 秒(ERROR): 150 次
wechat pre_send: miss 2351 / budget_exhausted 792 / ax_commit 18 / ax_deep 10
```

1.0.2 的熔断（单次 >1s → 冷却 60s）拦不住 200-900ms 的常规卡顿，
这就是用户长期感觉「输入法经常卡顿」的直接来源。

### 1.0.3 修复

- `recover_chinese_before_send` 现在把工作交给常驻后台线程 `wechat-recover`，
  `input_worker` 最多等 **150ms**；超时立即返回 `None`，走拼音 buffer。
  后台线程继续完成本次读取，结果作废；上一次未完成时不排队（直接返回 None）。
- 熔断保留（单次 >1s → `ax_cooldown=60s`）。

### IME 侧（1.0.1）

- `IMELog.write` 改异步串行队列（之前每次写日志都在调用线程 open/write/close/stat）。
- 候选框定位自适应：`firstRect(caret/marked)` 连续失败 3 次后以后直接走
  `attributes(forCharacterIndex: 0)`；attrs 也失败就重置并回退完整链。
  本机日志：527 次定位全部是 `place[attrs idx=0]`，firstRect 从未成功。
- 候选频率表仍为 2s debounce 原子写盘（非每键写）。

### 验证命令

```bash
# 修复后 lag 分布（应无 >1000ms，p50 显著下降）
grep -oE 'lag input_worker=[0-9]+ms' ~/Library/Application\ Support/DeskCap/logs/deskcap.log | grep -oE '[0-9]+' | sort -n | awk '{a[NR]=$1} END {printf "n=%d p50=%d p90=%d p99=%d max=%d\n", NR, a[int(NR*.5)], a[int(NR*.9)], a[int(NR*.99)], a[NR]}'
# IME 是否有卡顿或异常
grep -c 'error' ~/Library/Application\ Support/DeskCap/logs/ime.log
```

---

## 1.0.4 审查修复与 2026-12 上游对标（2026-12-18）

### 修复

| # | 问题 | 根因（实测） | 修复 |
|---|------|--------------|------|
| 1 | 维护/备份重复执行、每 30 分钟全量扫盘 | `engine::bootstrap` 的 `deskcap-maint`（启动 5s + 每 30 分钟 `run_maintenance`）与 `lib.rs` setup 的线程（60s + 每 6 小时）并存 | 唯一调度：`engine::bootstrap` 的 `deskcap-maint`，启动 60s 首跑、之后每 6h，日志仍 `maintenance auto:` |
| 2 | 超限清理 O(n²) 扫盘 | `maintenance::run_maintenance` 每删一个目录就重新递归 `dir_size` 全部 sessions + days | 总量只算一次，删除后从累计值扣减 |
| 3 | `/status` 每 2.5s 两次 `proc_pid_rusage` + 两次 UDP 探测 | 当前/峰值各调一次；`agent_api_urls` 与 `agent_api_lan_ip` 各建一次 socket | `meminfo::phys_footprint_mb_and_peak()` 单次 syscall；`netinfo::primary_lan_ipv4()` 30s 缓存 |
| 4 | `wechat-recover` 常驻线程 panic 后永久降级 | 线程内全裸 AX FFI；panic 后线程退出，1 格缓冲填满后 `try_send` 恒失败；`std::Mutex` 还可能把 panic 传给 `input_worker` | worker 内 `catch_unwind`，结果槽改 `parking_lot::Mutex`（不会毒化） |
| 5 | 微信 OCR 临时截图权限 0644 | `cropped.save(&path)` 走默认 umask，文件在共享 `/tmp`，同机其他用户可读聊天画面 | `OpenOptions::create_new(true).mode(0o600)` + 文件名带 pid；用完即删（成功/失败都删） |
| 6 | release 二进制编入构建机路径 | ① `wechat_mac.rs` 无条件 `env!("CARGO_MANIFEST_DIR")`；② `build.rs` 的 `cargo:rustc-env=DESKCAP_WECHAT_OCR=<绝对路径>` 被 `option_env!` 编进二进制（`strings` 实测含 `/Volumes/.../target/macos-helpers/...`） | ① 仅 `#[cfg(debug_assertions)]` 保留源码目录回退；② 删除 rustc-env 注入，改为运行时从 exe 同目录 / 相对 `target/macos-helpers` 查找；`strings` 验证不再含仓库绝对路径（残留 1 处来自第三方 `appkit-nsworkspace-bindings` 的 `file!()` 编译路径；CI 构建为 runner 路径，不含个人路径） |
| 7 | 每 90s 起一次 python3（解释器启动 + plist 解析），结果几乎总是 skip | `ime_keepalive::ensure_ime_listed` 无条件跑脚本 | 先 `/usr/bin/defaults read com.apple.HIToolbox AppleEnabledInputSources` 查 Bundle ID（几 ms），缺失才跑修复脚本 |
| 8 | 前端版本号闪现旧值 `1.0.19` | `useState("1.0.19")` 占位 | 初始空串，加载前显示 `…` |
| 9 | 交互无过渡/无键盘焦点样式 | CSS 只有 hover 颜色突变 | 按钮/页签/日期/列表 0.16s 过渡、`:focus-visible` 描边、细滚动条、`prefers-reduced-motion` 关闭动效 |
| 10 | 编译警告 / 死代码 | `cargo check` 7 条 warning：`icon_as_template` 已弃用（且重复调用两次）；`daybook::export_day`/`export_day_range`/`import_day_jsonl`、`Engine::export_day` 无调用方；Linux-only 字段在 macOS 触发 never-read | 改用 `icon_templated`；删除死函数与对应测试；Linux-only 字段加 `#[cfg(...)]`；`cargo check` **0 warnings**，`cargo test` **34 passed** |

### 依赖核对（2026-12-18，npm view / crates.io 实测）

| 包 | 本仓 | 最新稳定 | 结论 |
|----|------|----------|------|
| typescript | **7.1.2** | 7.1.2 | ✅ 本轮升（was 7.0.2） |
| @tauri-apps/api / cli | 2.13.0 / 2.13.1 | 同 | ✅ 最新 |
| react / react-dom | 19.3.1 | 19.3.1 | ✅ 最新 |
| vite / @vitejs/plugin-react | 8.4.4 / 6.3.1 | 同 | ✅ 最新 |
| vis-timeline / vis-data / date-fns / react-day-picker | 8.6.0 / 8.0.6 / 4.4.0 / 10.0.3 | 同 | ✅ 最新 |
| tauri / tauri-build | 2.13.1 / 2.8.1 | 2.13.1 / 2.8.1 | ✅ 最新 |
| tauri-plugin-autostart / single-instance | 2.7.0 / 2.5.5 | 同 | ✅ 最新 |
| xcap / axum / tokio / parking_lot | 0.10.1 / 0.8.9 / 1.54.2 / 0.13.0 | 同 | ✅ 最新 |
| dirs / uiautomation / arboard / rdev | 7.0.0 / 0.26.0 / 3.7.0 / 0.5.3 | 同 | ✅ 最新 |
| image / objc2 / uuid / regex / anyhow / thiserror / libc | 0.25.10 / 0.6.5 / 1.29.3 / 1.13.2 / 1.0.105 / 2.0.21 / 0.2.191 | 同 | ✅ 最新 |

CI 与本机自检：本机 `node -v` = v26.13.1，CI `node-version: 24`，`package.json engines.node >=24`，三处一致 ≥ 24。

### 2026-12 GitHub 上游对标

| 项目 | 规模（star） · 更新 | 做法 | 对本项目 |
|------|---------------------|------|----------|
| **WindInput 清风** | ~2.0k · 2026-12-17 · Rust · GPL-3.0 | 跨平台 Rust 输入法（Win TSF / macOS IMK / Linux fcitx5），轻量、主题、方案驱动 | 设计思路（轻量运行、候选 UI）可借鉴；**不引入**：GPL-3.0 与 MIT 分发不兼容，且无 Agent 日账接口 |
| **MSIME 水杉** | ~1.7k · 2026-12-17 · Rust · GPL-3.0 | 共享 Rust 输入引擎 + 各平台原生宿主；英文释义/候选翻译；**PRIVACY.md 逐条列出可核对的网络请求** | 借鉴「隐私可核对」文档做法（`SECURITY.md` 数据流清单）；不引入代码/引擎（GPL） |
| **ds-input** | 55 · 2026-06 · C++/Rust · MIT | LLM 整句拼音（OpenAI 兼容 API） | 不采用：会把输入内容发到外部 API，违反 local_only |
| **KeyCastr / Keyty** | 15.2k / 0.3k · 2026-12 | macOS 按键/鼠标可视化（演示用） | 不采用：屏幕叠加显示输入内容属于额外泄露面；保留其「显式权限说明」思路（本仓已有权限引导） |

结论：本轮**不替换内核**，仍为 IMK + librime + 自研候选前端；吸收的是「轻量、隐私可核对」两条工程线。

### 验证

```bash
cargo test --manifest-path src-tauri/Cargo.toml      # 34 passed（新增 LAN IP 缓存测试；删除死函数及其测试）
cargo check --manifest-path src-tauri/Cargo.toml     # 0 warnings
pnpm exec tsc --noEmit && pnpm build                 # TS 7.1.2 + Vite 8.4.4
# 本机装机后（2026-12-18 实测）：
curl -s http://127.0.0.1:8765/health                  # version 1.0.4
curl -s -H "Authorization: Bearer $(cat ~/Library/Application\ Support/DeskCap/agent.token)" http://127.0.0.1:8765/status | python3 -m json.tool | grep -E 'mem_mb|mem_peak_mb|state'
#   state=running · mem_mb=34 · mem_peak_mb=36 · 权限三项 true · agent_api_lan_ip 正常
#   无 token / 错 token → 401；正确 token → 200
grep 'maintenance auto:' ~/Library/Application\ Support/DeskCap/logs/deskcap.log | tail -2
#   每次启动 60s 后恰 1 条（不再有 5s/30min 的第二套）；之后每 6h
REPO_ROOT=$(git rev-parse --show-toplevel)
strings /Applications/DeskCap.app/Contents/MacOS/deskcap | grep -Fc "$REPO_ROOT"   # 0（仓库绝对路径）
```

> 本机 `/Library/Input Methods/DeskCapIME.app` 已为 **1.0.2**（build 3，Developer ID 签名，`codesign --verify --deep --strict` 通过）：
> `ime.log` 实测 `server up … v1.0.2`、`shared=/Library/Input Methods/DeskCapIME.app/Contents/Resources/rime-data`；
> 覆盖安装走 `INSTALL_TO_SYSTEM=1 bash macos-ime/scripts/build-and-install.sh`（管理员授权），装后清理 `macos-ime/build` 与 `.build-ime`。
