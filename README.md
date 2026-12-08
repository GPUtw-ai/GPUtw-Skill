# GPUtw MCP for Windows

一個可攜的 Windows x64 套件。Rust 執行檔負責啟動、轉接 stdio 和顯示通知區圖示，套件內附 GPUtw 官方 MCP 1.2.0 與 Node.js 22.23.5。一般使用只需要解壓縮並設定 MCP 用戶端。

## 在 Codex 使用

在解壓縮後的 `GPUtw-MCP` 資料夾透過 PowerShell 執行以下命令。

```powershell
codex mcp add gputw -- (Join-Path $PWD 'gputw-mcp.exe') --stdio
codex mcp get gputw
```

重新開啟 Codex，再開一個新聊天。可以請 Codex 用 GPUtw 的 `list-gpus` 查詢公開 GPU 目錄。其他支援 stdio 的 MCP 用戶端，把命令設為 `gputw-mcp.exe` 的絕對路徑，參數填 `--stdio`。

讀取帳號資訊或管理 GPUtw 資源時，請先設定使用者環境變數 `GPUTW_API_KEY`。若從桌面啟動 MCP 用戶端，可用 Windows 的「編輯您帳戶的環境變數」設定。公開 GPU 目錄可免金鑰查詢。

## 通知區圖示

- MCP 用戶端啟動伺服器時，Windows 工作列右側會自動顯示圖示。黃燈表示正在建立 MCP 連線，綠燈表示伺服器已回覆初始化。若 Windows 將圖示收合，請展開「顯示隱藏的圖示」。
- 同一個 Windows 工作階段只會顯示一個圖示。若有數個 MCP 用戶端，伺服器分別處理各自的連線，最後一個連線關閉時圖示才會消失。
- 在圖示上點右鍵，選 **關閉 GPUtw MCP**，會結束這個套件啟動的所有本機 MCP 連線與圖示。雲端 GPU 執行個體照常運作。重新連線時，MCP 用戶端會重新啟動伺服器和圖示。
- 若伺服器啟動失敗，錯誤會出現在用戶端的 MCP 日誌。

## 從原始碼組裝

準備 Windows x64 Rust MSVC 工具鏈、npm 和 PowerShell 7，然後在原始碼目錄執行以下命令。

```powershell
.\package-windows.ps1
```

輸出位於 `dist/GPUtw-MCP` 與 `dist/GPUtw-MCP-windows-x64.zip`。請一起移動整個 `GPUtw-MCP` 資料夾，官方伺服器和 Node.js 由 `runtime` 子目錄載入。

[GPUtw 官方 MCP 文件](https://gputw.ai/zh-TW/docs/ai-assistant) · [Codex MCP 設定](https://developers.openai.com/codex/mcp)
