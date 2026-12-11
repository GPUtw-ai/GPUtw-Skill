# 建置與測試

建置環境需要 Windows x64、Rust MSVC 工具鏈、Windows SDK、PowerShell 7 及 Windows 的 `tar.exe`。第一次建置需要能下載固定版本的上游套件。

```powershell
.\package-windows.ps1
cargo test --locked --manifest-path tray/Cargo.toml
python -m unittest discover -s tests -v
```

建置會產生 `dist/GPUtw-MCP`（含 `gputw-mcp.exe` 與 `gputw-mcp-cli.exe`）和 `dist/GPUtw-MCP-windows-x64.zip`。

## 桌面整合測試 {#desktop-integration-test}

桌面整合測試需要 Python 3.10 以上，以及檔案總管正在執行的互動式 Windows 工作階段。測試涵蓋 MCP 初始化、圖示註冊、多用戶端關閉、重新連線，以及在獨立測試群組中的具名金鑰。它也會在暫存專案中安裝、修改並更新 Skill。

## 本文件 {#this-documentation}

本站位於 `site/`，以 VitePress 建置。建置時也會為每個頁面及整份文件，以每種語言各產生一份 Markdown 與 PDF 檔案。

```powershell
cd site
npm ci
npx playwright install chromium
npm run build
```

`site/scripts/capture-screenshots.py` 會在獨立測試群組中使用示範資料，擷取英文與繁體中文版應用程式的螢幕截圖。

## 貢獻 {#contributing}

回報問題時，請附上啟動器版本、套件內的 `upstream.json`、Windows 版本、MCP 用戶端與重現步驟。分享任何日誌前，請移除 API 金鑰和帳號專用資料。若修改 stdio 或通知區域圖示，提交前請執行桌面整合測試。

## 授權與出處聲明 {#license-and-attribution}

發行套件的 `licenses/` 收錄 GPUtw MCP、Node.js 和內含相依套件的授權與聲明。本專案獨立維護的 Windows 啟動器採用 [MIT 授權](https://github.com/CXPhoenix/gputw-mcp-windows/blob/main/LICENSE)。
