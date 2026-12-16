<div align="center">

<img src="assets/icons/256x256.png" width="84" height="84" alt="FeatherKit" />

# FeatherKit

轻量、离线的 Windows 开发者工具箱，基于 Rust 与 [CPUI](https://cpui.io) 构建。

[![CI](https://github.com/fairyland-cat/FeatherKit-Enhanced/actions/workflows/ci.yml/badge.svg)](https://github.com/fairyland-cat/FeatherKit-Enhanced/actions/workflows/ci.yml)
[![Release](https://github.com/fairyland-cat/FeatherKit-Enhanced/actions/workflows/release.yml/badge.svg)](https://github.com/fairyland-cat/FeatherKit-Enhanced/releases/latest)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE)

[下载增强版](https://github.com/fairyland-cat/FeatherKit-Enhanced/releases/latest) · [更新日志](CHANGELOG.md) · [更新路线图](ROADMAP.md) · [上游仓库](https://github.com/Mystic-Stars/FeatherKit)

</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/home-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="assets/screenshots/home-light.png" />
    <img src="assets/screenshots/home-light.png" alt="FeatherKit 主页" width="100%" />
  </picture>
</p>

## 特性

- Rust + [CPUI](https://cpui.io) 纯原生渲染，单文件可执行，无 WebView / Electron 与后台常驻
- 内置 33 个本地离线工具，默认不发起网络请求（仅在手动检查更新时访问 GitHub Releases 并校验 SHA-256）
- 支持多标签页（拖拽重排、中键关闭、`Ctrl+1–9` 切换、关闭恢复）、剪贴板智能识别（`Ctrl+Shift+V`）、`Ctrl+K` 快速搜索、文件拖放与工具间“发送到…”
- 多行输入和输出采用等宽字体，可分别滚动。点击面板标题栏的 ↵ 切换自动换行，关闭后可以横向查看长行
- 内置四套浅色 / 深色配色（晴昼、宣纸、夜航、远山），支持中英文与无边框 / 系统窗口实时切换

## 界面预览

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/json-light.png" alt="JSON 格式化" />
      <br /><sub>JSON 格式化（晴昼）</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/jwt-dark.png" alt="JWT 调试器" />
      <br /><sub>JWT 调试器（夜航）</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/color-dark.png" alt="颜色转换" />
      <br /><sub>颜色转换（夜航）</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/settings-light.png" alt="外观与主题设置" />
      <br /><sub>外观与主题设置</sub>
    </td>
  </tr>
</table>

## 下载

本增强版提供预编译的 Windows x64 单文件程序，请从 [FeatherKit-Enhanced Releases](https://github.com/fairyland-cat/FeatherKit-Enhanced/releases/latest) 下载 `featherkit.exe`，并可用同页的 `SHA256SUMS.txt` 校验。

上游原版请前往 [Mystic-Stars/FeatherKit Releases](https://github.com/Mystic-Stars/FeatherKit/releases/latest)，提供便携版与 NSIS 安装程序。

## 内置工具（33）

| 分类 | 工具 |
| --- | --- |
| **转换** | JSON ↔ YAML、JSON ↔ TOML、CSV ↔ JSON（含表格预览）、时间戳转换、进制转换、Cron 解析、IP / CIDR 子网计算、Chmod 权限计算 |
| **编解码** | Base64 文本、Base64 图片、URL 编解码、HTML 实体、GZip 压缩、JWT 调试器（HS/RS/ES 验签）、X.509 证书解析、二维码生成、字符串转义 |
| **格式化** | JSON 格式化（含树视图筛选）、SQL 格式化、XML 格式化 |
| **生成** | 哈希 / 校验和 & HMAC、UUID / ULID、Lorem Ipsum、密码生成、JSON → 代码类型（TS/Rust/Go/Python） |
| **图形** | 颜色转换（HEX / RGB / HSL / HSV / CMYK、WCAG 对比度、色板）、色盲视觉模拟 |
| **测试** | 正则测试（含常用预设与速查）、JSONPath 测试 |
| **文本** | 文本工具（大小写 / 行处理 / 统计）、文本对比、列表比较、Markdown 预览 |

## 从源码构建

需要 Rust 1.89+（Windows 10 / 11）：

```powershell
cargo run -p featherkit --release   # 编译并运行
.\scripts\check.ps1                 # fmt / clippy / test / release 构建
```

如需打包 NSIS 安装程序（需先安装 `cargo-packager`）：

```powershell
Push-Location crates/featherkit; cargo packager --release --formats nsis; Pop-Location
```

## 同步上游更新

本仓库保留 `upstream` 远程指向上游项目。运行以下脚本可自动拉取、合并并推送（需设置 `GITHUB_TOKEN` 或使用已配置的 Git 凭据）：

```powershell
$env:GITHUB_TOKEN = "你的 Token"
.\scripts\sync-upstream.ps1
```

脚本默认使用合并方式；加 `-Rebase` 可改为变基（会强制推送，仅适用于个人独用分支）。

## 致谢与许可

本项目由 Claude 与 Gemini 辅助完成开发。

- 社区：[LINUX DO](https://linux.do)
- 功能参考：[DevToys](https://devtoys.app)
- 界面与配色参考：[Winc](https://winc.si)（GPL-3.0-or-later）
- 界面框架：[CPUI](https://cpui.io)
- 开源协议：[GNU GPL v3.0 or later](LICENSE)（第三方依赖许可见 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)）
