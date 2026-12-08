[![GPUtw MCP for Windows 專案橫幅](assets/banner.png)](#快速開始)

# GPUtw MCP for Windows

[English](README.md) · **繁體中文** · [日本語](README.ja.md) · [한국어](README.ko.md)

[![Windows x64](https://img.shields.io/badge/Windows-x64-1769e0?style=flat-square)](#快速開始)
[![Rust MSVC](https://img.shields.io/badge/Rust-MSVC-d04a22?style=flat-square&logo=rust&logoColor=white)](#建置與測試)
[![MCP stdio](https://img.shields.io/badge/MCP-stdio-147d85?style=flat-square)](#架構)
[![GPUtw 上游](https://img.shields.io/badge/Upstream-GPUtw-2555b3?style=flat-square)](https://github.com/GPUtw-ai/GPUtw-Skill/releases)

GPUtw 官方 MCP 的 Windows 可攜啟動器。Rust 程式會在 MCP 用戶端連線時啟動伺服器，並用一個通知區圖示呈現狀態、提供關閉功能及檢查官方更新。套件已內附官方 MCP 和所需的 Node.js 執行環境。

## 快速開始

1. 解壓縮 `GPUtw-MCP-windows-x64.zip`，並保留完整的 `GPUtw-MCP` 資料夾。
2. 在該資料夾開啟 PowerShell，將啟動器登錄到 Codex。

   ```powershell
   codex mcp add gputw -- (Join-Path $PWD 'gputw-mcp.exe') --stdio
   codex mcp get gputw
   ```

3. 重新開啟 Codex，請它透過 `list-gpus` 查詢公開 GPU 目錄。若使用其他支援 stdio 的 MCP 用戶端，請將命令設為 `gputw-mcp.exe` 的完整路徑，並加上 `--stdio` 參數。

公開 GPU 目錄可免金鑰查詢。使用帳號專用工具前，請在 MCP 用戶端設定檔中為這個伺服器指定 `GPUTW_API_KEY`，再重新開啟用戶端。這樣只有啟動器會拿到金鑰。

```powershell
codex mcp add gputw --env GPUTW_API_KEY=你的金鑰 -- (Join-Path $PWD 'gputw-mcp.exe') --stdio
```

啟動器也會讀取 Windows 使用者環境變數 `GPUTW_API_KEY`。這種設定方式會把金鑰以明文存放在登錄檔，並傳給你啟動的每個程式，請只在用戶端無法個別設定環境變數時使用。

## 安全注意事項

- 請將 `GPUtw-MCP` 資料夾放在只有你能寫入的位置。能修改這個資料夾的人就能替換啟動器或內附的 Node.js。
- 啟動器會在啟動官方 MCP 前移除 `NODE_OPTIONS`、`NODE_PATH`、`NODE_COMPILE_CACHE` 和 `NODE_TLS_REJECT_UNAUTHORIZED`。使用自訂憑證的網路環境請改用 `NODE_EXTRA_CA_CERTS`。

## 通知區圖示

| 狀態或動作 | 行為 |
| --- | --- |
| 黃燈 | MCP 伺服器正在啟動。 |
| 綠燈 | 官方伺服器已回覆 MCP 初始化。 |
| **關閉 GPUtw MCP** | 結束本套件啟動的所有本機 MCP 連線，並收起圖示。雲端 GPU 執行個體照常運作。 |
| **檢查官方更新** | 立即查詢 GitHub 和 npm 上的官方版本。 |
| **官方發行紀錄** | 開啟 GPUtw 的 GitHub Releases。 |

同一個 Windows 工作階段的用戶端共用一個圖示。最後一個連線結束時，圖示會消失。若圖示收合，請展開工作列的「顯示隱藏的圖示」。

## 架構

```text
MCP 用戶端 ── stdio ── Rust 啟動器 ── stdio ── GPUtw 官方 MCP
                           └── Windows 通知區與更新通知
```

本儲存庫維護 Windows 整合及打包。GPUtw 的工具和 API 行為由官方儲存庫維護。[upstream.json](upstream.json) 固定套件使用的 GitHub 發行標籤、MCP npm 版本、來源提交和完整性校驗值。GitHub 發行的是 Skill 儲存庫版本，npm 發行的是 MCP 伺服器版本，兩組版號可各自更新。[GPUtw 官方 MCP 文件](https://gputw.ai/zh-TW/docs/ai-assistant)

## 上游更新

MCP 連線期間，啟動器會在背景檢查正式版本，每個 Windows 使用者每天最多自動查詢一次。GitHub 或 npm 有較新的版本時會顯示通知。目前封包會繼續使用內附版本，直到維護者建置並部署更新的套件。

在解壓縮後的資料夾執行以下命令，可立即檢查兩個來源。

```powershell
& .\gputw-mcp.exe --check-updates | ConvertFrom-Json
```

### 更新封包內的版本

1. 先閱讀 [GPUtw 官方發行紀錄](https://github.com/GPUtw-ai/GPUtw-Skill/releases)，選定要打包的 GitHub 標籤和 npm 版本。在原始碼目錄預覽這組版本。以下用目前固定的 `v1.3.0` 和 `1.2.0` 為例。

   ```powershell
   .\update-upstream.ps1 -RepoTag v1.3.0 -McpVersion 1.2.0
   ```

2. 開啟命令列顯示的預覽資料夾，查閱 `candidate-upstream.json` 和 `bundle-imports.txt`。確認來源提交、獨立執行所需的匯入項及內嵌相依套件的授權清單，再套用候選版本。

   ```powershell
   .\update-upstream.ps1 -ReviewedManifest 'path\to\candidate-upstream.json'
   .\package-windows.ps1 -VerifyUpstream
   ```

3. 重新打包並執行桌面整合測試，再提交版本固定檔和相關相容性修改。替換已安裝的套件前，先結束正在運作的 MCP 連線。

## 建置與測試

建置環境需要 Windows x64、Rust MSVC 工具鏈、Windows SDK、PowerShell 7 及 Windows 的 `tar.exe`。第一次建置需要下載指定的官方套件。

```powershell
.\package-windows.ps1
cargo test --locked --manifest-path tray/Cargo.toml
python -m unittest discover -s tests -v
```

產物位於 `dist/GPUtw-MCP` 和 `dist/GPUtw-MCP-windows-x64.zip`。桌面整合測試需要 Python 3.10 以上，以及正在運作的 Windows 檔案總管。測試涵蓋 MCP 初始化、圖示註冊、多用戶端關閉與重新連線。

## 貢獻與問題回報

回報問題時，請附上啟動器版本、套件內的 `upstream.json`、Windows 版本、MCP 用戶端與重現步驟。分享日誌前請遮蔽 API 金鑰和帳號專用資料。若修改 stdio 或通知區圖示，提交前請執行桌面整合測試。

## 授權與致謝

套件的 `licenses/` 收錄 GPUtw MCP、Node.js 和內含相依套件的授權與聲明。本專案獨立維護的 Windows 啟動器尚未選定授權。
