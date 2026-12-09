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

### 金鑰

公開 GPU 目錄可免金鑰查詢。使用帳號專用工具前，請把 GPUtw 金鑰存成具名金鑰：點兩下 `gputw-mcp.exe` 開啟「GPUtw MCP 管理」，按「新增金鑰…」，再用「連接到 AI 工具…」複製登錄指令。指令只寫金鑰名稱，不含金鑰本身。也可以在 PowerShell 使用 `gputw-mcp-cli.exe`：

```powershell
.\gputw-mcp-cli.exe key add school --default
codex mcp add gputw '--' (Join-Path $PWD 'gputw-mcp.exe') --stdio --key school
```

具名金鑰存放在目前 Windows 帳號的認證管理員。每個連線依序採用第一個存在的金鑰：`--key` 指定的金鑰（找不到時拒絕啟動）、MCP 用戶端為這個伺服器設定的 `GPUTW_API_KEY`、預設金鑰、使用者環境變數 `GPUTW_API_KEY`。執行 `.\gputw-mcp-cli.exe key resolve` 可以查看目前會用哪一個。若 AI 工具在無法讀取認證管理員的沙箱中啟動本程式，請改在用戶端為這個伺服器設定 `GPUTW_API_KEY`。沙箱可能以另一個 Windows 帳號執行，請不要在沙箱中執行 `gputw-mcp-cli.exe key add`，金鑰會存進沙箱的帳號。

使用者環境變數 `GPUTW_API_KEY` 會把金鑰以明文存放在登錄檔，並傳給你啟動的每個程式。管理視窗會提供匯入為具名金鑰的選項。

不帶參數執行 `.\gputw-mcp-cli.exe` 會列出所有指令；加上 `--json` 會輸出供程式讀取的格式。

### GPUtw Skill

套件內附 `upstream.json` 固定版本的 GPUtw 官方 Skill，讓 AI 助理學會使用 GPUtw。可以在「GPUtw MCP 管理」的「Skill」分頁按「安裝到資料夾…」安裝到專案，也可以在 PowerShell 執行：

```powershell
.\gputw-mcp-cli.exe skill install C:\work\my-project
.\gputw-mcp-cli.exe skill status
.\gputw-mcp-cli.exe skill update --all
```

| AI 工具 | 專案中的位置 |
| --- | --- |
| Claude Code | `.claude\skills\gputw\`；`commands\gputw-*.md` 另外複製到 `.claude\commands\` |
| Codex、Gemini CLI | `.agents\skills\gputw\`（兩者共用一份） |

用 `--agent claude,codex,gemini` 選擇 AI 工具，預設三者全選。每個 Skill 副本都有 `.gputw-skill.json` 記錄安裝了哪些檔案，所以可以把副本提交到 git，隊友也能用同樣方式更新。更新時只取代你沒改過的檔案：保留本地修改、不放回你刪掉的檔案，也不碰你自己新增的檔案。`skill diff` 列出本地修改與套件內版本的差異，加上 `--force <檔案>` 或 `--force-all` 才會覆蓋。用 `skill pin` 釘選的專案在 `skill update --all` 時略過。沒有 `.gputw-skill.json` 的資料夾（例如你自己 clone 的 Skill）一律不會更動。要取得新版 Skill，請換用新版套件。較舊的套件不會把較新套件裝的副本降版：這種專案顯示為「比套件新」，更新時一律略過，加上 `--force-all` 也一樣。確定要換回舊版時，對那個專案執行 `skill update <專案資料夾> --downgrade`。

## 安全注意事項

- 請將 `GPUtw-MCP` 資料夾放在只有你能寫入的位置。能修改這個資料夾的人就能替換啟動器或內附的 Node.js。
- 啟動器會在啟動官方 MCP 前移除 `NODE_OPTIONS`、`NODE_PATH`、`NODE_COMPILE_CACHE` 和 `NODE_TLS_REJECT_UNAUTHORIZED`。使用自訂憑證的網路環境請改用 `NODE_EXTRA_CA_CERTS`。
- `gputw-mcp.exe` 與 `gputw-mcp-cli.exe` 只從 System32 載入執行期 DLL，拒絕含有金鑰的命令列參數，畫面上只顯示金鑰的最後 4 碼。
- Skill 安裝只寫入所選專案中的 `.claude\skills\gputw\`、`.claude\commands\gputw-*.md` 與 `.agents\skills\gputw\`，拒絕符號連結與 junction，並以 `upstream.json` 固定的 SHA-256 檢查套件內每個 Skill 檔案。

## 通知區圖示

| 狀態或動作 | 行為 |
| --- | --- |
| 黃燈 | MCP 伺服器正在啟動。 |
| 綠燈 | 官方伺服器已回覆 MCP 初始化。 |
| **金鑰：…** | 這個連線使用的金鑰；GPUtw 拒絕這支金鑰或接近到期日時會加註。 |
| **管理…** | 開啟「GPUtw MCP 管理」。 |
| **平台狀態：…** | 顯示 GPUtw 平台正常運作、效能降低或服務受影響；點選後開啟狀態頁。 |
| **平台公告 (N)** | 列出進行中的平台公告；點選任一則開啟狀態頁。 |
| **關閉 GPUtw MCP** | 結束本套件啟動的所有本機 MCP 連線，並收起圖示。雲端 GPU 執行個體照常運作。 |
| **檢查官方更新** | 立即查詢 GitHub 和 npm 上的官方版本。 |
| **官方發行紀錄** | 開啟 GPUtw 的 GitHub Releases。 |

Windows 顯示語言為繁體中文時，選單與通知使用繁體中文，其他語言一律使用英文。具名金鑰找不到或被 GPUtw 拒絕時會跳出通知；到期日前 14 天、3 天與當天也會各提醒一次。

擁有圖示的行程會在取得圖示時、之後每 10 分鐘，向 `api.gputw.ai` 讀取平台狀態與平台公告，不送出金鑰，也不跟隨轉址。新的重要公告、平台狀態變差與恢復正常運作會以通知顯示（同時有多件時合併成一則）；其他公告只列在選單中。點選通知或選單項目，會依 Windows 顯示語言以繁體中文、日文或英文開啟狀態頁。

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

產物位於 `dist/GPUtw-MCP`（含 `gputw-mcp.exe` 與 `gputw-mcp-cli.exe`）和 `dist/GPUtw-MCP-windows-x64.zip`。桌面整合測試需要 Python 3.10 以上，以及已登入且檔案總管正在運作的 Windows 工作階段。測試涵蓋 MCP 初始化、圖示註冊、多用戶端關閉、重新連線，以及在獨立測試群組中的具名金鑰。

套件也包含 `skill\` 資料夾，內容是 `upstream.json` 固定的 Skill 檔案。整合測試也會在暫存專案中安裝、修改並更新 Skill。

## 貢獻與問題回報

回報問題時，請附上啟動器版本、套件內的 `upstream.json`、Windows 版本、MCP 用戶端與重現步驟。分享日誌前請遮蔽 API 金鑰和帳號專用資料。若修改 stdio 或通知區圖示，提交前請執行桌面整合測試。

## 授權與致謝

套件的 `licenses/` 收錄 GPUtw MCP、Node.js 和內含相依套件的授權與聲明。本專案獨立維護的 Windows 啟動器尚未選定授權。
