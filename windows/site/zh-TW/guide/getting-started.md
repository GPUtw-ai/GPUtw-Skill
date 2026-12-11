# 快速開始

GPUtw MCP for Windows 是 GPUtw 官方 MCP 伺服器的可攜啟動器。MCP 用戶端連線時，Rust 啟動器會啟動伺服器，並提供一個通知區域圖示，讓你查看狀態、關閉伺服器及檢查官方發行版本。壓縮檔已內附官方伺服器與它使用的 Node.js 執行環境，不需要另外安裝任何東西。

## 安裝 {#install}

1. 從 GitHub 最新發行版本下載 `GPUtw-MCP-windows-x64.zip`。本站頂端的 **下載** 選單有連結。
2. 解壓縮並保留完整的 `GPUtw-MCP` 資料夾。請放在只有你能寫入的位置（參閱[安全注意事項](./security)）。

::: warning 不要從暫存資料夾執行
若直接從 ZIP 或暫存資料夾執行啟動器，「GPUtw MCP 管理」會顯示警告，且不讓你複製登錄指令。請先把整個資料夾解壓縮到固定位置。
:::

## 登錄到 AI 工具 {#register-with-your-ai-tool}

在解壓縮後的資料夾開啟 PowerShell，將啟動器登錄到 Codex：

```powershell
codex mcp add gputw -- (Join-Path $PWD 'gputw-mcp.exe') --stdio
codex mcp get gputw
```

重新開啟 Codex，請它透過 `list-gpus` 查詢公開 GPU 目錄。

若使用其他支援 stdio 的 MCP 用戶端，請將命令設為 `gputw-mcp.exe` 的完整路徑，並以 `--stdio` 作為參數。

## 開啟「GPUtw MCP 管理」 {#open-gputw-mcp-manager}

點兩下 `gputw-mcp.exe` 開啟 **「GPUtw MCP 管理」**。「金鑰」分頁列出你的金鑰及正在使用它們的連線；「Skill」分頁可將 GPUtw Skill 安裝到專案。

<figure class="doc-figure">

![「GPUtw MCP 管理」的「金鑰」分頁](/screenshots/zh-TW/manager-keys.png)

<figcaption>「GPUtw MCP 管理」的「金鑰」分頁</figcaption>
</figure>

管理視窗會引導你完成前幾個步驟：

1. **新增金鑰**：按 **「新增金鑰…」**，貼上在 GPUtw 建立的金鑰。
2. **連接到 AI 工具**：按 **「連接到 AI 工具…」**，在 PowerShell 執行登錄指令。
3. **試用**：重新開啟 AI 工具，請它列出你的 GPUtw 執行個體。

公開目錄可免金鑰查詢。帳號專用工具需要金鑰：參閱 [API 金鑰](./api-keys)。

## 下一步 {#next-steps}

- [API 金鑰](./api-keys)：具名金鑰、預設金鑰，以及連線會使用哪一支金鑰。
- [GPUtw Skill](./skill)：讓你的 AI 助理學會使用 GPUtw。
- [通知區域](./notification-area)：圖示與選單顯示的內容。
