# 架構

```text
MCP client ── stdio ── Rust launcher ── stdio ── Official GPUtw MCP
                            └── Windows tray and update notifications
```

MCP 用戶端會啟動 `gputw-mcp.exe --stdio`。Rust 啟動器為這個連線決定要用的金鑰，以內附的 Node.js 執行環境啟動 GPUtw 官方 MCP 伺服器，並透過 stdio 在兩者之間傳遞 MCP 訊息。同一個啟動器也為該 Windows 工作階段中的所有用戶端掌管通知區域圖示。

## 本儲存庫維護的範圍 {#what-this-repository-maintains}

本儲存庫維護 Windows 整合及打包。GPUtw 的 MCP 工具和 API 行為由 GPUtw 在自己的儲存庫維護。

[`upstream.json`](https://github.com/CXPhoenix/gputw-mcp-windows/blob/main/upstream.json) 固定套件使用的上游 GitHub 發行標籤、MCP npm 版本、來源提交和完整性校驗值。GitHub 發行的是 Skill 儲存庫版本，npm 發行的是 MCP 伺服器，所以兩組版號可以各自更新。

MCP 工具本身請參閱 [GPUtw 官方 MCP 文件](https://gputw.ai/zh-TW/docs/ai-assistant)。

## 套件內容 {#the-package}

建置會產生 `dist/GPUtw-MCP`（含 `gputw-mcp.exe` 與 `gputw-mcp-cli.exe`）和 `dist/GPUtw-MCP-windows-x64.zip`。套件也包含：

- GPUtw 官方 MCP 伺服器及它使用的 Node.js 執行環境，
- `skill\`，`upstream.json` 固定的 Skill 檔案，
- `licenses\`，GPUtw MCP、Node.js 和內含相依套件的授權與聲明。
