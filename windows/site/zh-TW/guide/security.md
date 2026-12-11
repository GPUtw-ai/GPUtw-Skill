# 安全注意事項

- 請將 `GPUtw-MCP` 資料夾放在只有你能寫入的位置。能修改這個資料夾的人就能替換啟動器或內附的 Node.js。
- 啟動器會在啟動官方 MCP 前移除 `NODE_OPTIONS`、`NODE_PATH`、`NODE_COMPILE_CACHE` 和 `NODE_TLS_REJECT_UNAUTHORIZED`。使用自訂憑證授權單位的網路環境請改用 `NODE_EXTRA_CA_CERTS`。
- `gputw-mcp.exe` 與 `gputw-mcp-cli.exe` 只從 System32 載入執行期 DLL。它們拒絕含有金鑰的命令列參數，畫面上只顯示金鑰的最後 4 碼。
- Skill 安裝只寫入所選專案中的 `.claude\skills\gputw\`、`.claude\commands\gputw-*.md` 與 `.agents\skills\gputw\`。它拒絕符號連結與 junction，並以 `upstream.json` 固定的 SHA-256 檢查套件內每個 Skill 檔案。

## 金鑰存放的位置 {#where-keys-are-kept}

具名金鑰存放在目前 Windows 帳號的 Windows 認證管理員，不存在檔案中。登錄指令只寫金鑰名稱，一律不含金鑰本身。

使用者環境變數 `GPUTW_API_KEY` 會把金鑰以明文存放在登錄檔，並傳給你啟動的每個程式。請改為匯入成具名金鑰（參閱 [API 金鑰](./api-keys#the-gputw-api-key-user-variable)）。

## 回報問題 {#reporting-a-problem}

分享任何日誌前，請移除 API 金鑰和帳號專用資料。回報問題時應附上哪些資訊，請參閱[建置與測試](../reference/build-and-test#contributing)。
