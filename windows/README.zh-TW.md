[![GPUtw MCP for Windows 專案橫幅](assets/banner.png)](#快速開始)

# GPUtw MCP for Windows

[English](README.md) · **繁體中文** · [日本語](README.ja.md) · [한국어](README.ko.md)

[![Windows x64](https://img.shields.io/badge/Windows-x64-1769e0?style=flat-square)](#快速開始)
[![Rust MSVC](https://img.shields.io/badge/Rust-MSVC-d04a22?style=flat-square&logo=rust&logoColor=white)](https://cxphoenix.github.io/gputw-mcp-windows/zh-TW/reference/build-and-test)
[![MCP stdio](https://img.shields.io/badge/MCP-stdio-147d85?style=flat-square)](https://cxphoenix.github.io/gputw-mcp-windows/zh-TW/reference/architecture)
[![GPUtw 上游](https://img.shields.io/badge/Upstream-GPUtw-2555b3?style=flat-square)](https://github.com/GPUtw-ai/GPUtw-Skill/releases)

GPUtw 官方 MCP 的 Windows 可攜啟動器。Rust 程式會在 MCP 用戶端連線時啟動伺服器，並用一個通知區圖示呈現狀態、提供關閉功能及檢查官方更新。套件已內附官方 MCP 和所需的 Node.js 執行環境。

> [!NOTE]
> **社群貢獻，現已納入 GPUtw 官方 Skill。** 由 CXPh03n1x（FHSH）開發，2026-12-11 起收錄於 [GPUtw-ai/GPUtw-Skill](https://github.com/GPUtw-ai/GPUtw-Skill)，問題請在那裡回報。感謝 CXPh03n1x！

## 快速開始

1. 解壓縮 `GPUtw-MCP-windows-x64.zip`，並保留完整的 `GPUtw-MCP` 資料夾。
2. 在該資料夾開啟 PowerShell，將啟動器登錄到 Codex。

   ```powershell
   codex mcp add gputw -- (Join-Path $PWD 'gputw-mcp.exe') --stdio
   codex mcp get gputw
   ```

3. 重新開啟 Codex，請它透過 `list-gpus` 查詢公開 GPU 目錄。若使用其他支援 stdio 的 MCP 用戶端，請將命令設為 `gputw-mcp.exe` 的完整路徑，並加上 `--stdio` 參數。

## 使用文件

完整的使用文件與 App 實際畫面截圖都在 **[https://cxphoenix.github.io/gputw-mcp-windows/zh-TW/](https://cxphoenix.github.io/gputw-mcp-windows/zh-TW/)**。每一頁都能下載成 Markdown 或 PDF，網站上方的「下載」選單也提供整份文件的單一檔案。

- [快速開始](https://cxphoenix.github.io/gputw-mcp-windows/zh-TW/guide/getting-started)
- [API 金鑰](https://cxphoenix.github.io/gputw-mcp-windows/zh-TW/guide/api-keys)
- [GPUtw Skill](https://cxphoenix.github.io/gputw-mcp-windows/zh-TW/guide/skill)
- [通知區域](https://cxphoenix.github.io/gputw-mcp-windows/zh-TW/guide/notification-area)
- [安全注意事項](https://cxphoenix.github.io/gputw-mcp-windows/zh-TW/guide/security)
- [命令列](https://cxphoenix.github.io/gputw-mcp-windows/zh-TW/reference/cli)
- [架構](https://cxphoenix.github.io/gputw-mcp-windows/zh-TW/reference/architecture)
- [上游更新](https://cxphoenix.github.io/gputw-mcp-windows/zh-TW/reference/upstream-updates)
- [建置與測試](https://cxphoenix.github.io/gputw-mcp-windows/zh-TW/reference/build-and-test)
- [版本紀錄](https://cxphoenix.github.io/gputw-mcp-windows/zh-TW/changelog)

## 授權與致謝

套件的 `licenses/` 收錄 GPUtw MCP、Node.js 和內含相依套件的授權與聲明。本專案獨立維護的 Windows 啟動器採用 [MIT 授權](LICENSE)。

## 作者

CXPh03n1x (FHSH)

## AI 使用聲明

本專案使用 Codex 及 Claude 協助建置。

## 參與貢獻

開 issue 或 pull request 前請先閱讀 [CONTRIBUTING.md](CONTRIBUTING.md)；回報資安漏洞請見 [SECURITY.md](SECURITY.md)。所有參與者都須遵守[行為準則](CODE_OF_CONDUCT.md)。
