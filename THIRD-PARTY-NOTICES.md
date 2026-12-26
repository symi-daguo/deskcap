# 第三方组件与许可声明（THIRD-PARTY NOTICES）

DeskCap（含 `DeskCap.app` 与 macOS 输入法 `DeskCapIME.app`）是**开源项目**：
自研代码以 **MIT License** 发布（见 `LICENSE`，版权 `DeskCap Contributors`）。
项目**分发并使用**下列第三方开源组件；每个组件按其自身许可条款使用，
本项目不对其重新授权。其中 Rime 数据与派生方案 YAML 为 **LGPL-3.0**（见 §2）。

> 更新日期：2026-12-26（补充版权署名明细与固定版本源码入口） · 适用版本：DeskCap **1.0.7** / DeskCapIME **1.0.3**
>
> **许可口径**：自研代码 MIT；Rime 词库 LGPL-3.0。
> 许可全文见仓库 `licenses/` 目录；安装包内随附于 **`Contents/Resources/licenses/`**（另附 `LICENSE` 与本文件）。
>
> **随包许可合规（1.0.5 补齐）**：LGPL-3.0（GPL-3.0 引用文本）、Unicode License v3、BSD-3-Clause、Apache-2.0
> 均随二进制包分发全文与版权声明，满足再分发条款。

## 1. 输入法运行时（macOS）

| 组件 | 版本 | 许可 | 用途 | 是否修改 |
|------|------|------|------|----------|
| [librime](https://github.com/rime/librime) | 1.x | **BSD 3-Clause** | 拼音引擎（`librime.1.dylib`） | 否，原样动态链接 |
| [OpenCC](https://github.com/BYVoid/OpenCC) | 1.4.2 | **Apache-2.0** | 简繁转换（`libopencc.1.4.dylib`） | 否 |
| [LevelDB](https://github.com/google/leveldb) | 1.x | **BSD 3-Clause** | librime 用户词典存储（`libleveldb.1.dylib`） | 否 |

三者均以**未修改的动态库**形式随 app 分发：librime 与 LevelDB 的 **BSD-3-Clause** 全文见
`licenses/BSD-3-Clause.txt`（随包 `Contents/Resources/licenses/BSD-3-Clause.txt`），OpenCC 的
Apache-2.0 全文见 `licenses/Apache-2.0.txt`。当前打包版本：librime 1.17.0（Homebrew，上游最新 1.19.0）、
OpenCC 1.4.2、LevelDB 1.23。

## 2. Rime 方案与数据（LGPL-3.0，重要）

`macos-ime/rime-data/` 下下列文件来自 Rime 生态，**许可为 GNU LGPL v3**：

| 文件 | 上游 | 许可 | 说明 |
|------|------|------|------|
| `luna_pinyin.dict.yaml` | [rime-luna-pinyin](https://github.com/rime/rime-luna-pinyin) | LGPL-3.0 | 朙月拼音词典（未修改） |
| `luna_pinyin.schema.yaml` | rime-luna-pinyin | LGPL-3.0 | 朙月拼音方案（未修改） |
| `pinyin.yaml` | rime-luna-pinyin | LGPL-3.0 | 模糊音/简拼/纠错规则（未修改） |
| `essay.txt` | [rime-essay](https://github.com/rime/rime-essay) | LGPL-3.0 | 八股文语料（未修改） |
| `punctuation.yaml` | [rime-prelude](https://github.com/rime/rime-prelude) | LGPL-3.0 | 标点规则（未修改） |
| `symbols.yaml` | rime-prelude | LGPL-3.0 | 符号表（未修改） |
| **`deskcap_pinyin.schema.yaml`** | **本项目派生** | **LGPL-3.0** | 基于 luna 方案 + 简体 + 官方模糊/简拼模板组合而成（**派生作品，按 LGPL 同许可分发**） |

### LGPL-3.0 合规措施（本项目的具体做法）

1. **运行时加载，不静态嵌入**：IME 进程在启动时从 app bundle 的
   `Contents/Resources/rime-data/` 与用户目录
   `~/Library/Application Support/DeskCap/rime/` 读取方案与词典；
   方案数据**不编译进任何二进制**。这符合 LGPL v3 §4(d)(1) 的
   "shared library mechanism" 等效要求。
2. **用户可替换 / 修改**：用户目录的同名文件**优先于** bundle 内置文件，
   用户可直接编辑或替换（见 `docs/mac-ops.md` 词表覆盖说明）。
3. **随附许可全文**：`licenses/LGPL-3.0.txt` + `licenses/GPL-3.0.txt`
   （LGPL v3 以 GPL v3 为基础，需同时提供）。
4. **列出修改**：除上表标注"派生"的 `deskcap_pinyin.schema.yaml` 外，
   其余 LGPL 文件均为**原样分发**，未作修改。

### 原始版权署名与致谢（均随源文件原样保留）

上游 `LICENSE` 为 GNU LGPL v3 全文（许可文本本身 `Copyright (C) 2007 Free Software Foundation, Inc. <http://fsf.org/>`）。
项目文件的著作权署名体现在各源文件头部与上游仓库信息中，本项目原样保留未删改：

- **朙月拼音方案与词典**（`luna_pinyin.*`、`pinyin.yaml`）：文件头部署名 **`Rime Developers <rime-devel@googlegroups.com>`**；
  `luna_pinyin.schema.yaml` 的 `author` 字段具名 **`佛振 <chen.sst@gmail.com>`**（方案版本 `0.31`，词典版本 `2024.02.10`）。
  `luna_pinyin.dict.yaml` 头部保留的上游致谢来源一并保留：CC-CEDICT、Android open source project（PinyinIME）、
  Chewing（新酷音）、三拼簡繁詞庫 0.9、opencc、萌典等。
- **八股文语料**（`essay.txt`）：Rime 默认词汇表，上游项目 [rime/rime-essay](https://github.com/rime/rime-essay) 由 **Rime Developers / Rime 社区**维护，授权 LGPL-3.0。
- **标点与符号**（`punctuation.yaml`、`symbols.yaml`）：Rime 基础配置，上游项目 [rime/rime-prelude](https://github.com/rime/rime-prelude) 由 **Rime Developers / Rime 社区**维护，授权 LGPL-3.0。
- **派生方案**（`deskcap_pinyin.schema.yaml`）：基于上述 LGPL 方案与规则模板组合，版权归 DeskCap Contributors 与上游原方案作者，整体按 **LGPL-3.0** 提供。

### 对应源码入口（可直接获取的固定版本地址）

- 本仓库词库与方案源文件（对应 `v1.0.7` 发布版本）：
  https://github.com/symi-daguo/deskcap/tree/v1.0.7/macos-ime/rime-data
  （`main` 持续更新入口：https://github.com/symi-daguo/deskcap/tree/main/macos-ime/rime-data ）
- 词库、英文释义生成与打包脚本（对应 `v1.0.7`）：
  https://github.com/symi-daguo/deskcap/tree/v1.0.7/macos-ime/scripts
- 上游源码仓库：
  - rime-luna-pinyin：https://github.com/rime/rime-luna-pinyin
  - rime-essay：https://github.com/rime/rime-essay
  - rime-prelude：https://github.com/rime/rime-prelude
  - librime（BSD-3-Clause 动态库源码）：https://github.com/rime/librime

### 不属于 LGPL 的自有文件

- `deskcap_hot.dict.yaml`（热词）、`key_bindings.yaml`、`default.yaml`、`_schema_version`：DeskCap 自建，
  版权归本项目（MIT）。
- `glossary.en.tsv` 为**混合来源**（自建释义优先 + Unicode Unihan 补充，见下节 §2b），不再表述为「不含第三方数据」。

## 2b. 候选英文释义数据（Unicode License v3）

`macos-ime/rime-data/glossary.en.tsv` 共 **14,952 条数据**（单字 14,681 条 + 词组 271 条），
其中单字部分由自建 442 条（人工校订优先）与 [Unicode Unihan Database](https://www.unicode.org/charts/unihan.html)
`kDefinition` 字段（`Unihan_Readings.txt`）补充组成。

| 项 | 说明 |
|---|---|
| 许可 | **Unicode License v3**（全文见 `licenses/UNICODE-LICENSE.txt`，随包 `Contents/Resources/licenses/`） |
| 版权 | © Unicode, Inc. |
| 使用方式 | 摘取 `kDefinition` → 清洗成候选框单行释义（去括号注释、跳过姓氏/异体字、最多两义、≤44 字符） |
| 修改 | **是**（清洗与截断，见 `macos-ime/scripts/gen-glossary.py --unihan`） |
| 覆盖范围 | 仅 `essay.txt` 中 **rime 能打出**的 20746 个单字，未全量收录 |
| 自建部分 | 442 条人工校订单字（`gen-glossary.py --check` 实测输出）+ 271 条词组 **优先**，不被覆盖 |

**明确未使用**：
- ECDICT（MIT）—— 是**英→中**词典，方向与本需求相反
- CC-CEDICT（CC-BY-SA 4.0）—— ShareAlike 传染性，与本项目 MIT 发布口径不兼容，未采用

重新生成：`python3 macos-ime/scripts/gen-glossary.py --unihan <Unihan_Readings.txt>`

## 3. 桌面应用（跨端）

| 组件 | 版本 | 许可 | 用途 |
|------|------|------|------|
| [Tauri](https://github.com/tauri-apps/tauri) | 2.13.1 | MIT / Apache-2.0（双许可） | 应用外壳、打包 |
| [React](https://github.com/facebook/react) | 19.3.1 | MIT | 工作台 UI |
| [react-day-picker](https://github.com/gpbl/react-day-picker) | 10.0.3 | MIT | 日期选择面板 |
| [vis-timeline](https://github.com/visjs/vis-timeline) | 8.8.0 | MIT / Apache-2.0 | 24h 时间轴 |
| [TypeScript](https://www.typescriptlang.org/) | 7.1.2 | Apache-2.0 | 前端类型检查 |
| [Vite](https://vite.dev/) | 8.4.6 | MIT | 前端构建 |
| [date-fns](https://github.com/date-fns/date-fns) | 4.4.0 | MIT | 时间处理 |
| Rust crates | 见 `src-tauri/Cargo.lock` | 见各 crate `license` 字段 | 采集/存储/HTTP |

`cargo metadata` 全量核查结果：**Rust 依赖中无 GPL / AGPL 组件**
（2026-10-20 初核；2026-12-25 依赖升级后 `Cargo.toml` 仅 MIT / Apache-2.0 / BSD 许可包，无 GPL/AGPL）。

核心 Rust crates 版本（`Cargo.lock` 实测，2026-12-25）：tauri 2.13.1 · tauri-build 2.8.1 · axum 0.8.9 ·
tokio 1.55.0 · xcap 0.11.0 · parking_lot 0.13.0 · dirs 7.0.0 · uiautomation 0.26.0 · arboard 3.7.0 ·
uuid 1.30.0 · thiserror 2.0.24 · serde 1.0.230 · serde_json 1.0.157 · chrono 0.4.46。

## 4. 明确未使用的组件

- 自研代码**无** GPL / AGPL；Rime 数据与派生 YAML 为 **LGPL-3.0**（已按 LGPL 条款随附许可全文，见 §2）
- **无** 收费 SDK / 需授权密钥的第三方服务
- **无** Google Fonts / CDN 资源（UI 仅用系统字体）
- **无** `IMKCandidates`（系统类，非第三方）

## 5. 源码入口与联系

- **项目源码总入口**：https://github.com/symi-daguo/deskcap
- **Rime 词库对应源码（v1.0.7 固定版本）**：https://github.com/symi-daguo/deskcap/tree/v1.0.7/macos-ime/rime-data
  （Rime 词库与方案的"对应源码"即上述 YAML / TXT 源文件本身，可直接编辑、修改并在本地重新加载；派生文件的生成/构建脚本见
  https://github.com/symi-daguo/deskcap/tree/v1.0.7/macos-ime/scripts ）。
- 许可疑问可通过 GitHub Issues 联系 DeskCap Contributors：
  https://github.com/symi-daguo/deskcap/issues
