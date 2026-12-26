# Mac 运维与合规（DeskCap 1.0.7 + DeskCapIME 1.0.3）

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
| DeskCap.app | **1.0.5** | 菜单栏「**亖**」；1.0.5 修复输入延迟无界兜底、日志节流与 0700/0600 权限、随包许可全文 |
| DeskCapIME | **1.0.3** | **1.0.3**（build 4）：词频脏写、rank 不整表复制、主线程不读 token、debug 日志默认关+rename 轮转、圆角选中+双向翻页+翻转几何修正、译词语言 2s TTL 生效、随包许可全文。**1.0.2**：随 DeskCap 1.0.4 发布。**1.0.1**：`IMELog.write` 异步串行队列 + 候选框定位自适应（连续 3 次 `firstRect` 失败改走 `attributes(0)`）。**1.0.0**：候选框贴字跟随 + 1.5 万条译词 + AX 预算 |（3s 请求超时 / 6s 资源超时）+ 失败重试 2 次（4xx 不重试）——修 DeskCap 重启期间 commit 丢失。**0.6.47**：新增**候选译词**（默认关闭，`GlossaryLanguage` 控制；`Glossary.swift` + `rime-data/glossary.<lang>.tsv`，`gen-glossary.py` 生成；用户目录词表不被重新打包覆盖）。**0.6.46**：删 0.6.45 的窗口高度半阈值 heuristic flip（fragile，且 `hostWindow(of:)` 返 nil 时仍把 top-left 当 bottom-left 用 → 候选框永在屏左上），改为 同类 IMK 输入法 式**纯信任 host `attributes(...)`** + `NSScreen.screens.contains` 兜底 + `applyRect` 严格 clamp；30ms 重试阈值 20pt → **50pt**（抗 Chromium IPC 同步抖动 5–15pt 亚像素抖动，20pt 每次都触发 re-place 导致「乱跑」）。**0.6.45**：`makeScreenRect`/`hostWindow(of:)` 引入；phraseBoost 与 preedit 音节数**解耦** —— 只要候选 ≥2 字恒得 `+1_000_000`，单字 `counts*100`，多字永远压单字。**0.6.44**：revert 0.6.43 的 `isWindowRelative` 假阳性。**0.6.41**：fresh input 永远高亮 `displayed[0]`。**0.6.40/0.6.39**：确定性 placement（无鼠标启发式）+ fuzzy/简拼/纠错走上游 `pinyin.yaml` + FrequencyTracker debounce+LRU+flush + schema `_schema_version` 自动 reseed |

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

候选词后**同行**显示一条目标语言释义（字号更小，单行 chip），不会盖过要输入的文字。
**默认关闭**（`GlossaryLanguage` 未设或为 `off` 时不显示）。

```sh
# 开启英语译词（几秒内生效，无需重启 IME —— 语言设置 2s 缓存 TTL）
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
任一字查不到就不显示 —— 宁缺毋滥。释义截断到 **12 字符**（`Glossary.maxGlossChars`），单候选宽度上限 170pt。

**缓存与生效时机**：语言开关（`GlossaryLanguage`）在 **2 秒缓存 TTL** 后自动生效（1.0.3 修复；此前缓存永久不失效、
`invalidate()` 无人调用）；**词表文件内容本身的修改需重启输入法进程重新加载**（`entries(for:)` 为进程内缓存，避免打字时反复读盘）。

**数据来源与许可**（更正旧文错误描述）：随包 `rime-data/glossary.en.tsv` 共 **14,952 条数据**（单字 14,681 + 词组 271）——
单字为自建校订（442 条优先）+ **Unicode Unihan `kDefinition` 补充**，许可为 **Unicode License v3**
（全文在 `licenses/UNICODE-LICENSE.txt`，并随包在 `Contents/Resources/licenses/`）；词组为自撰。
用户目录 `~/Library/Application Support/DeskCap/rime/glossary.en.tsv` 若存在则优先覆盖 bundle 种子（安装脚本只在用户目录缺失该文件时播种、不覆盖已有用户词表；读取时先读 bundle 再读用户目录，同名词条由用户目录覆盖）。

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

CI 与本机自检：本机 `node -v` = v26.15.0，CI `node-version: 24`，`package.json engines.node >=24`，三处一致 ≥ 24。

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


---

## 1.0.5 / IME 1.0.3 全面审查与上游拉取比对（2026-12-25，ponytail-audit 最新版 + PUA）

### Skills 版本核验（联网查上游仓库）

| Skill | 本地位置 | 上游 | 核验结果 |
|---|---|---|---|
| ponytail | `~/.workbuddy/skills/ponytail`（v5.4.0） | [DietrichGebert/ponytail](https://github.com/DietrichGebert/ponytail) | 最新 release/tag **v5.4.0**（2026-12-12）；`SKILL.md` 与上游 `main` **逐字节一致** |
| ponytail-audit | `~/.workbuddy/skills/ponytail-audit` | 同上 `skills/ponytail-audit` | `SKILL.md` 与上游 `main` **逐字节一致**（最新） |
| PUA | `~/.workbuddy/skills/pua` | [tanweai/pua](https://github.com/tanweai/pua) | 最新 release **v3.5.1**（2026-09-09）；`SKILL.md` 与上游 `main` `skills/pua/SKILL.md` **逐字节一致**（最新） |

三者均已在本地正确部署，版本即上游最新，本轮直接按最新文本执行审查。

### 审查发现与修复（correct → safe → holds under load → tested → fast → lean）

**Must fix（已修）**

1. **输入线程仍有绕过的无界同步恢复（延迟根因）**：1.0.3 只把 `recover_chinese_before_send` 搬进后台 150ms 等待，漏了 `engine.rs` 的 `emit_typing_segment → upgrade_chat_typing_from_ax → recover_chinese_on_send` —— 它在调用线程（含 `input_worker`）上**同步**执行 `snapshot_committed_text`（250ms 预算）+ `ax_recover_chinese`（deep AX）+ `sleep(80ms)` + 第二次 `ax_recover_chinese` + `ocr_composer_chinese`（OCR helper 子进程 `.output()` 无超时等待）。这解释了为何 1.0.4 时期日志仍有 `lag input_worker` ERROR（12-22~12-25 实测单文件仍见 8424ms、8424/1244ms 等破千毫秒项，5 天合计 max 20.5s）。
   **修复**：删除 `recover_chinese_on_send`（无其它调用方），统一走 `recover_chinese_before_send`（后台 worker + 150ms 有界 + 熔断 + `catch_unwind`）；`on_mouse_click` / `on_key_input` 仅在缓冲区确有未落盘文本（`has_open_input()`）时才触发 `pre_upgrade`，没有打字的点击不再白跑 AX/OCR。
2. **IME 每次上屏都重写词频 JSON（反复擦写）**：`FrequencyTracker.hide() → flush()` 无脏判断，每次候选窗隐藏（即每次上屏）都原子重写整个 `deskcap_freq.json`（~50 KB，一天上千次）。**修复**：增加 `dirty` 标志，`record` 置脏、仅脏时落盘，无变化 0 写盘。
3. **IME 日志整文件重写与刷屏（反复擦写 + 主线程开销）**：`CandidateWindow` 每帧 `show` 写 1 行、定位探测再写多条 `IMELog.write`；`IMELog` 超 256 KB 即「读全文 → 取后半 → 整文件重写」。**修复**：热路径全部走 `IMELog.debug`（`@autoclosure` 延迟求值，默认关闭，主线程零字符串拼接；排障用 `defaults write com.office.deskcap.inputmethod.symi IMEDebugLog -bool true` 后重启输入法开启）；超限改 **O(1) rename** 到 `ime.log.1`（512 KB 上限，单备份）；时间戳加 `MM-dd`；目录 `0700`、文件 `0600`。
4. **设置页切换译词语言不生效（正确性）**：`Glossary.cachedLanguage` 永久缓存，注释声称由 `invalidate()` 失效，但全仓 `invalidate()` **零调用方** → 工作台切换语言必须重启输入法才生效。**修复**：语言缓存改 **2 秒 TTL**（每次打字周期最多读一次 UserDefaults，几秒内生效），删除无调用方的 `invalidate()`，词表文件内容改动仍需重启加载（避免打字中反复读盘解析 50k 行卡主线程）。

**Should fix（已修）**

- **词频排序每键整表复制字典**：`rank()` 每次复制整个 `counts`（最多 20,000 项）→ 改为只取当前 5 个候选对应的 `Int` 数组。
- **输入法主线程读 token 文件**：`Bridge.send` 每次 flush 在主线程同步 `String(contentsOfFile: agent.token)` → 读文件与组包移到 `ioQueue` 后台队列，URLSession 仍为异步发送。
- **候选面板底部翻转几何错误 + 最后一页仍显示 `∨` + 不支持点击翻上一页**：`setFrameTopLeftPoint` 的 y 是面板**顶边**，旧 `applyRect` 把翻转后的 `origin.y` 放在 `rect.maxY`（导致面板整片压在文字上），且底部溢出判断按 `y` 向上增长（方向反了）；`moreLabel` 用 `pageCount <= 1` 判断导致最后一页仍显示 `∨`。**修复**：按顶边语义重写 `applyRect` 双向夹紧，加入会话最大高度记忆（借鉴 MSIME `flipDecisionHeight` 思路）；`prevLabel(‹)`/`moreLabel(∨)` 双向可点翻页（`page` 与 `pageCount` 判断可见性）。
- **DeskCap 日志刷屏与权限过宽**：`wechat pre_send` 的 `miss` / `budget_exhausted` 每次尽力恢复都打 INFO（几千条/5 天）→ 新增 `logutil::info_throttled`（60s 按 key 节流，保留命中日志与限频留痕）；`logutil` 原先默认 `logs/` 0755、`deskcap.log` 0644 → 改目录 `0700`、OpenOptions `.mode(0o600)`，启动时收紧历史文件权限。
- **`/ime/commit` 元数据无长度上限**：`app` 截断至 200 字、`source` 截断至 64 字（`text` 上限 2000 字不变）。
- **死代码与文档脱节的 UI 文案**：删 `recover_chinese_on_send`、`Glossary.invalidate`；UI「译词在候选词下方」改为「后同行」、去掉写死的词表条数、截图提示注明「开启最小 60」（后端 `<60` 会归 0）；`RimeEngine` 的 `distribution_version` 由硬编码 `"0.6"` 改读 bundle 版本。
- **AGENTS / 内置 Skill / NOTICE / README 脱节**：`AGENTS.md` 中 IME 版本与 `macos-ime/PONYTAIL-AUDIT` 死路径、图标路径已修正；`skills/deskcap/SKILL.md` 里的 `Product version: 1.0.22` / `IME 0.6.55` / `releases/DeskCap_1.0.11_x64-setup.exe` 等过时描述已更正为 1.0.5 / 1.0.3 与 CI Releases 渠道。

**开源合规补齐（发现的真实缺口）**

- **安装包内缺许可全文**：此前桌面 `.app` 与 IME `.app` 的 `Contents/Resources/` 只有图标和 rime-data，THIRD-PARTY 声称的「随附许可全文」实际只存在于仓库。本轮：
  - `tauri.conf.json` 增加 `bundle.resources`；`build-and-install.sh` 增加资源拷贝 → 两端 `.app/Contents/Resources/` 内均包含 `LICENSE`、`THIRD-PARTY-NOTICES.md` 与 `licenses/`（实测打包目录确认）。
  - `glossary.en.tsv` 含 Unicode Unihan 数据（Unicode License v3 要求附版权与全文），原 `licenses/` 只有 LGPL/GPL/Apache，现补齐 **`licenses/UNICODE-LICENSE.txt`** 与 **`licenses/BSD-3-Clause.txt`**（librime / LevelDB）；THIRD-PARTY、`rime-data/NOTICE.md`、`gen-glossary.py` 注释中「glossary 不含第三方词库」的矛盾表述已更正并写明准确词表条数（14,952 条）。
  - **`licenses/GPL-3.0.txt` 保留**：LGPL-3.0 以 GPL-3.0 为基础，许可正文要求一并附 GPL-3.0 文本（`NOTICE.md` 与 THIRD-PARTY 均已引用），不删。

### 输入法上游最新版本拉取与优劣势比对（2026-12-25）

| 上游 | 最新版本与日期（GitHub API 实测） | 优势 | 相对本项目的不足 / 不适用原因 | 本轮吸收点（独立实现，未复制 GPL 代码） |
|---|---|---|---|---|
| **WindInput 清风** | 稳定 `v0.136.0`（2026-12-04）；预发布 `v0.137.0-beta.2`（2026-12-23）；main 2026-12-25 活跃 | Rust 跨平台（TSF/IMK/fcitx5）自研引擎、轻量、主题市场、方案驱动 | GPL-3.0（与 MIT 闭源/混合分发不兼容）；不含 Agent 日账采集通道 | 轻量运行与资源收敛目标（本轮删词频全量写、减少主线程 IO） |
| **MSIME 水杉** | macOS `platforms/macos/version.txt` = **0.63.0**（main 2026-12-25 活跃）；Windows release `windows-v0.9.0`（2026-12-24） | 跨平台共享 Rust 引擎 + 原生宿主；候选 UI 完成度高（动效、主题、翻页组件）；离线释义、PRIVACY 可核对 | GPL-3.0；本体含可选云联想/统计上报（非零遥测） | 借鉴 `CandidatePlacement` 的 `flipDecisionHeight`（会话最大高度防翻页上下跳动）与 `CandidatePager` 双向翻页（`CandidatePager.h`） |
| **Squirrel 鼠须管** | 稳定 tag `1.1.2`（2026-01-14）；rolling `latest` 构建 2026-12-22 更新 | 同核 librime、最成熟的 macOS 词库/配置生态；`SquirrelPanel` 有 `canPageUp`/`canPageDown` 双向翻页指示与显式偏移（offsetHeight） | GPL-3.0；候选框 UI 主题较多但无日账上报 | 借鉴 `SquirrelPanel.swift` 的 `canPageUp: page > 0` / `canPageDown: !lastPage` 双向翻页逻辑（独立 Swift 实现） |
| **librime**（引擎库） | 上游 release `1.19.0`（2026-12-19）；Homebrew stable `1.18.0_2` | 拼音引擎上游持续维护（1.18.0 11-25，1.19.0 12-19） | BSD-3（库本身可商用），但词库 `rime-luna-pinyin` / `rime-essay` 为 LGPL-3.0 | 本机 Homebrew 当前为 **1.17.0_2**（动态链接原样使用，未改源码）；本轮尝试 `brew upgrade librime` 因本机到 ghcr.io bottle 下载 5 分钟超时未完成，动态库 ABI 兼容，不影响运行 |
| **ds-input / KeyCastr / Keyty** | ds-input 55★（2026-06 后未动）；KeyCastr 15.2k★；Keyty ~287★ | LLM 整句转换（ds-input）/ 演示按键可视化（KeyCastr/Keyty） | 会把输入发外部 API 或把按键画在屏幕上（泄露面） | 不采用，明确排除 |

### 技术栈最新核对（2026-12-25，npm view / crates.io API 实测）

| 包 | 本轮版本 | 上游最新 | 上游发布日期 | 结论 |
|---|---|---|---|---|
| xcap (crate) | **0.11.0** | 0.11.0 | 2026-12-22 | ✅ 本轮升（0.10.1 → 0.11.0，编译与调用兼容） |
| tokio (crate) | **1.55.0** | 1.55.0 | 2026-12-20 | ✅ 本轮升（1.54.2 → 1.55.0） |
| uuid (crate) | **1.30.0** | 1.30.0 | 2026-12-22 | ✅ 本轮升（1.29.3 → 1.30.0） |
| thiserror (crate) | **2.0.24** | 2.0.24 | 2026-12-23 | ✅ 本轮升（2.0.21 → 2.0.24） |
| tauri / tauri-build | 2.13.1 / 2.8.1 | 2.13.1 / 2.8.1 | — | ✅ 已最新 |
| axum / serde / serde_json | 0.8.9 / 1.0.230 / 1.0.157 | 同左 | — | ✅ 已最新 |
| parking_lot / dirs / uiautomation / arboard | 0.13.0 / 7.0.0 / 0.26.0 / 3.7.0 | 同左 | — | ✅ 已最新 |
| image / objc2 / regex / anyhow | 0.25.10 / 0.6.5 / 1.13.2 / 1.0.105 | 同左 | — | ✅ 已最新 |
| vite (npm) | **8.4.6** | 8.4.6 | 2026-12 | ✅ 本轮升（8.4.4 → 8.4.6） |
| @vitejs/plugin-react | **6.4.0** | 6.4.0 | 2026-12 | ✅ 本轮升（6.3.1 → 6.4.0） |
| vis-timeline | **8.8.0** | 8.8.0 | 2026-12 | ✅ 本轮升（8.6.0 → 8.8.0） |
| typescript / react / react-dom | 7.1.2 / 19.3.1 / 19.3.1 | 同左 | — | ✅ 已最新 |
| @tauri-apps/api / cli / plugin-autostart | 2.13.0 / 2.13.1 / 2.7.0 | 同左 | — | ✅ 已最新 |
| Node | 本机 v26.15.0 · CI 24 | v26 Active LTS | — | ✅ `engines.node >=24`，三处一致 |

### 本地验证命令

```bash
cargo test --manifest-path src-tauri/Cargo.toml          # 35 passed（新增 info_throttled 节流测试）
cargo check --manifest-path src-tauri/Cargo.toml --all-targets  # 0 warnings
pnpm exec tsc --noEmit && pnpm build                     # TS 7.1.2 + Vite 8.4.6 通过
# Swift 逻辑自检（dirty 脏写与 rank 排序，独立编译运行）→ ALL_SWIFT_TESTS_PASS
# 两端安装包 Contents/Resources/licenses 检查 → 5 份许可全文随包
# API 全端点实测 → 200（Bearer）/ 401（无 token）/ 400（空 commit）/ /config 不含 token
```

### 本机实测记录（2026-12-25 15:40，DeskCap 1.0.5 + IME 1.0.3 已装本机）

- **安装与签名**：`/Applications/DeskCap.app` = **1.0.5**、`/Library/Input Methods/DeskCapIME.app` = **1.0.3**（build 4）；
  两端 `codesign --verify --deep --strict` 均通过（Developer ID + hardened runtime）；两进程各 **1 个**（无多实例）。
- **随包许可 MD5 一致**（Python `hashlib.md5` 对仓库与已安装包内文件实测比对）：
  `BSD-3-Clause.txt` = `60359ba5aa25bf1f3427cfa1bcb8484b`、`UNICODE-LICENSE.txt` = `c490f5033caed9d519db6af60f7b55eb`
  在桌面端与输入法包内均与仓库逐字一致（`THIRD-PARTY-NOTICES.md` 同样一致）。
- **资源占用**：DeskCap `state=running`、`mem_mb=31`、`mem_peak_mb=37 MB`；IME RSS 约 **35 MB**；空闲 CPU 约 0%。
  启动后 60s `maintenance auto` 准时出现一次（`deleted_sessions=0`，正常保底巡检）。
- **权限收紧**：数据根目录、`logs/`、`sessions/` 均为 `drwx------`（`0700`）；`deskcap.log` / `deskcap.log.1` / `ime.log` 均为 `-rw-------`（`0600`）。
  已清理本机遗留的 `*.old-20261021-*` 与 3 个 `ime-active.sb-*` 废弃临时文件；构建目录 `.app` 均已反注册并删除。
- **API 实测**：`/health` 返回 `version=1.0.5`、`cloud_upload=false`；`/status` `/knowledge/day/summary` `/knowledge/day` `/days` `/config` `/events` 均 200；
  无 token / 错 token 401；`/config` 不含 `agent_api_token`；`/knowledge/day` 仅含文本类事件（无 mouse_click 流）；`/ime/commit` 无 token 401、空 text 400。
- **Swift 逻辑测试**：临时独立编译测试（不进仓库）验证 `rank` 排序与 `FrequencyTracker` 脏写：无新 record 时连续 `flush()` 文件 mtime 不变（0 写盘），
  `record` 后 `flush()` mtime 更新，输出 `ALL_SWIFT_TESTS_PASS`。
- **其它本地清理 / 修复**：
  - 修复 `scripts/gen-icons.py`：历史批量替换把 5 个 Apple iconset 文件名写成假邮箱且尺寸重复，已还原为标准 10 项（用 `/tmp` 实测 `iconutil` 成功生成 1024px icns，未改动仓库现有图标）；
    删除外部 ImageMagick `identify` 调用，改纯 Python PIL 逐层校验 ICO（含 32px 首层检查）。
  - `lag input_worker` 的无界同步路径已从源码彻底移除（全仓 `recover_chinese_on_send` 调用 0 处，函数已删），上线后随使用观察 lag 指标收敛。


---

## 1.0.6 语音输入采集：方案分析与实测（2026-12-25）

### 现场取证（用户反馈「语音说了很多话完全没识别」）

1. **用户的话其实部分已被 AX 采到，但残缺、重复且混入 UI 占位符**：
   - 日账 16:15:57–16:16:21 在某桌面 AI 客户端抓到 160 / 6 / 173 / 108 / 25 字几段语音转写汉字（非键盘输入）；
   - 但同窗口反复出现占位文本 `今天帮你做些什么？@ 添加上下文...`（`AXValue` 开头带 `\ufeff\n`）、`发消息或创建任务...`、
     `rangeDom`，以及切到 Clash Verge 换节点时抓到代理节点名 `🇭🇰 Super 香港01`；
   - 相邻记录出现整段重叠重发（173 字内重复 160 字里的句子）与开头缺字。
2. **AX 探针实测**：桌面 AI 客户端输入框 role = `AXTextArea`，空态 `AXValue` = `"\ufeff\n今天帮你做些什么？…"`（27 字符，`AXPlaceholderValue` 为空）；
   豆包输入框 role = `AXTextArea`，空态 `AXValue` = `"发消息或创建任务... / 使用技能 @ 添加资料"`（placeholder 直接放在 `AXValue` 里）。

### 根因（代码级）

- `ax_text.rs` 的 `prev.is_empty()` 把任何首次非空读数当「草稿基线」跳过；且 `value_of` 把 `AXValue == ""` 过滤成 `None` → 空输入框时
  `focused_text` 返回 `None` → poller `delta.reset()` → 清空后下一段语音又变「首次基线」被跳过或切掉前缀。
- 非 chat 也调用 `strip_ime_composing`（把含汉字文本开头的英文剥掉）+ `accept_value` 末尾 `n <= 800` 兜底放行非编辑角色 → 标题/静态文本混入。
- 把整框 diff 的 `remove` 模拟成键盘 Backspace 打向「只存未落盘增量的 typing 缓冲」→ 删错对象；叠加 `emit_with_app` 的
  `last_emitted_typing` 全局前缀去重 → 重发已记录的中段、截断新句开头。
- 键盘 Latin 被 `defer_to_ax` 丢弃 → 手敲英文依赖 AX 全框 diff，单字增量又被 `is_agent_noise_text`（`n <= 1`）当噪声过滤。

### 选型结论（多端、低内存、简单）

- **不做麦克风持续收音 + 本地 ASR（whisper.cpp / sherpa-onnx）**：模型与推理内存数百 MB 至 GB 级、CPU 常驻高、需要麦克风权限并录下私密环境音；
  而语音输入已经在上屏前转成了准确汉字，直接取输入框文本增量内存增量近零。
- **采用方案**：复用现有 AX（macOS）与 UIA（Windows）线程，共用纯状态机 `text_delta::ComposerDelta`（无新 crate 依赖）；
  输入框文本增量走 `ingest_observed_delta` 合入打字缓冲（近 3s 键盘字符窗口判重 + `merge_into_buffer` 只追加/替换未落盘尾字）。

### 验证

- `cargo test` **45 passed**（含 `full_pipeline_voice_session_exact_text` 端到端管线测试：同前缀两段语音、清空间隔、流式改字拼回原文）；
  `cargo check --all-targets` **0 warnings**。
- 本机实测：安装 DeskCap **1.0.6** 后 `mem_mb=32 / mem_peak_mb=40`、权限三项 true；用户在桌面 AI 客户端中语音输入短句
  （「检查候选框位置与输入稳定性问题」15 字）作为单条干净记录落盘，无占位文本污染。


---

## 1.0.7 完整性（去省略号）· 点击只统计 · API/Skill 脱敏（2026-12-25）

### 1. 「省略号 / 截断」来源核实

- UI 截断（主因）：`App.tsx` 实时流 `.slice(0, 80)`（剪贴板 60 字）、`DayTimeline24.tsx` 的 `summarize()` 超 140 字拼接 `'…'` → 数据在库里但工作台只显示前 80/140 字加省略号。
- 落盘截断（少数）：`text_delta` 的 `.take(800)` 与剪贴板 `MAX_CLIPBOARD_CHARS = 8000`（超上限时追加 `'…'`）。今日日账实测单条 typing 最大恰好 800 字。
- 修复：前端**全部完整显示文本**（自动换行 `pre-wrap` / `word-break`），后端上限放宽到 **20,000 字**（文本增量）与 **64,000 字**（剪贴板），正常语音/办公内容不再被切。

### 2. 鼠标单击与方向键

- 此前日账 `is_knowledge_event` 包含 `mouse_click` → 今日日账 **1,090 条逐条 `mouse_click` vs 425 条 `typing`**，点击流水比文字多 2.5 倍。
- 1.0.7 起配置 **`record_click_detail` 默认 `false`**：单击只计入 `pending_clicks`，每 60s（`deskcap-flush`）与 `stop()` 聚合写 `click_count`（仅 `{count, aggregate: true}`，无坐标/按钮明细），`summary.by_app[].mouse_click` 同时统计历史 `mouse_click` 与新 `click_count`；需要排障时用户在设置页勾「记录逐条点击明细」恢复逐条记录。
- 方向键（上下左右 keycode 123–126）在键盘映射中本就返回 None，不落正文；工作台「实时流」只显示文本知识（`typing` + `clipboard_*`）。

### 3. API 与 Skill 脱敏、安全

- `POST /ime/commit` 限制 **loopback only**（`ConnectInfo`）：本机 `127.0.0.1` 实测 400（空文本），从本机 LAN IP 调实测 **403**。
- `/status`（HTTP）不再返回 `exe_path` 与 `current_app.path`；`segment_path`/`last_backup` 只返回文件名（实测输出 `…_1798191284.jsonl` 而非 `/Users/...`）。
- 文本接口响应增加 `privacy`（`redaction: secrets+pii_v1`、`applied_rules` 9 条、`api_only`、`clicks_policy`、`second_pass_required`），`data.text` 经 `privacy::redact_for_agent`（密钥 + 手机号 + 身份证 + Luhn 银行卡），命中标记 `agent_redacted: true`；`/knowledge/day` 去掉 `path_hint`。
- `skills/deskcap/SKILL.md` 同步写明：API-only（禁读本地文件）、点击只走 summary、方向键不入正文、`privacy` 字段含义与 Agent 二次脱敏代码（内网 IP / 邮箱本地部分 / 本机用户目录 / token 兜底）。

### 4. CI 与 Release 核验（2026-12-25）

- `cargo test` **48 passed**（含 1.0.7 点击聚合默认关闭与 Luhn 银行卡脱敏用例）；`package.json` / `tauri.conf.json` / `Cargo.toml` 版本均为 **1.0.7**。
- CI runner 调整：桌面 `dmg` 与 `ime` 均固定在 **`macos-15`（arm64 独立池）** 原生编译，避开 `macos-latest`（macOS 26）排队 15 分钟被取消与已退役 `macos-13`；`windows-latest` 不变。三 job 秒级分配 runner。
- **签名实测（诚实记录）**：当前仓库**未配置** `APPLE_CERTIFICATE_P12` 等 Secrets，故 CI 产出的 `DeskCap_1.0.7_aarch64.dmg` 与 `DeskCapIME.zip` 均为 **`Signature=adhoc`（未公证）**，`stapler validate` 返回无票据；`.exe` 未签名。已同步修正 README、`releases/README.md`、AGENTS.md 与 workflow Release 模板中的签名说明，并在远端 Release notes 明确告知放行方式（右键打开 / `xattr -cr`）。
- 随包许可证实测与仓库逐字节一致：桌面 `.app` `Resources/licenses/`（5 份许可）+ `LICENSE` + `THIRD-PARTY-NOTICES.md` 共 **7 份 MD5 全匹配**；IME `.app` `Contents/Resources/` 含 `LICENSE`、`THIRD-PARTY-NOTICES.md`、`licenses/` 与 `rime-data/luna_pinyin.dict.yaml`。
- 本机安装运行：桌面 `1.0.7`（本机 Developer ID 签名，`codesign --verify --deep --strict` 通过）与 `/Library/Input Methods/DeskCapIME.app` `1.0.3` 单实例运行；连续运行 1 小时 RSS 约 **54 MB / 23 MB**，日志 `0700`/`0600`，近 1 小时 **0 panic、0 input_worker 延迟告警**。

---

## 1.0.8 对外代号清理与合规收尾（2026-12-26）

- **对外接口与界面文案清理**：`/knowledge` 响应 `usage` 字段、`/config` 响应 `note` 字段与 `src/App.tsx` Agent 页 3 处标签中的内部协作代号改为通用 Agent 表述；公开文档、Skill 与 `docs/archive/`、`docs/mac-ops.md` 中残留的内部应用代号一并中性化（`config.rs` 应用名匹配与 `text_delta.rs` 测试输入键属功能测试数据，不影响对外展示）。
- **历史文档隐私核查**：对 `docs/archive/`、`docs/mac-ops.md` 全量扫描个人姓名、Team ID、公司全称、非回环 IP、令牌、手机号、`/Users/`、`/Volumes/` 路径，**0 命中**；按「文件删除决策归维护者」原则保留历史审计记录不删档。
- **广告法与许可**：宣传页、README、Release 说明去除绝对化宣传用语；统一写明「自研代码 MIT；Rime 词库 LGPL-3.0」，附原始版权署名与固定版本源码入口；宣传页与主站首页页脚不展示公司全称，仅保留居中的备案号与工信部链接。
- **Release 校验自动化**：`build.yml` `release` job 新增 `Generate SHA256SUMS` 步骤，打 tag 时自动生成并随附 `SHA256SUMS.txt`（含三端安装包 SHA-256）；本机与 CI 产物一致性以 `SHA256SUMS.txt` 为准。
