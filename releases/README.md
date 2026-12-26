# DeskCap releases

## 安装包从哪来

**由 GitHub Actions 统一构建**，不在仓库里存二进制：

| 渠道 | 内容 | 保留 |
|------|------|------|
| [Releases](https://github.com/symi-daguo/deskcap/releases) | 打 tag `v*` 时 CI 自动发布的正式包 | 永久 |
| [Actions](https://github.com/symi-daguo/deskcap/actions) → 某次 run 底部 `Artifacts` | 每次 push 的构建产物 | 30 天 |

`.gitignore` 排除了 `releases/*.dmg` / `*.exe` / `*.msi` / `*.app` —— 仓库只保留源码。

## 当前产物清单（CI 产出）

> 最新版本：**v1.0.8**（DeskCap 1.0.8 / DeskCapIME 1.0.3）；旧版安装包保留在 Releases 页。

| 平台 | 文件 | 来源 job |
|------|------|----------|
| macOS (Apple Silicon) | `DeskCap_<版本>_aarch64.dmg` | `DeskCap · macOS (dmg)` |
| 完整性校验清单 | `SHA256SUMS.txt`（上述三端资产的 SHA-256） | `release` job 统一生成 |
| macOS 输入法 | `DeskCapIME.zip`（解压得 `DeskCapIME.app`） | `DeskCapIME · macOS` |
| Windows x64 | `DeskCap_<版本>_x64-setup.exe` | `DeskCap · Windows (nsis)` |

## 签名状态

- **当前仓库（未配 Apple Secrets）**：Releases 与 Actions 的 macOS 包（`.dmg` 与 `DeskCapIME.zip`）实测均为 **ad-hoc 签名、未公证**（`codesign` 显示 `Signature=adhoc`）→ macOS 首次打开被拦截时右键「打开」，或执行 `xattr -cr` 解除隔离。
- **已配 Apple Secrets / Fork 自配凭据**：CI 自动切换为 **Developer ID 签名 + Apple 公证 + stapler 票据**，双击即装。
- Windows 安装包未签名 → SmartScreen 提示时「更多信息 → 仍要运行」。

在仓库 Secrets 配好下面**五项**后，CI 自动切到 **Developer ID 签名 + Apple 公证**：

```
APPLE_CERTIFICATE_P12       base64 编码的 .p12
APPLE_CERTIFICATE_PASSWORD  .p12 密码
APPLE_ID                    Apple ID
APPLE_TEAM_ID               Team ID
APPLE_APP_PASSWORD          App 专用密码
```

## 本地构建（仅开发自测）

```bash
# 本地签名（可选；不设则 ad-hoc）——仓库里不写死任何人的证书
export APPLE_SIGNING_IDENTITY="Developer ID Application"
pnpm tauri build --bundles dmg        # → src-tauri/target/release/bundle/dmg/
bash scripts/copy-mac-release.sh      # 复制到 releases/（本地用，不进版本库）
INSTALL_TO_SYSTEM=1 bash macos-ime/scripts/build-and-install.sh   # 输入法
```

下载正式包后可执行 `shasum -a 256 -c SHA256SUMS.txt` 核对完整性。

**不要**把本地产物提交进仓库 —— CI 是统一分发构建入口。
