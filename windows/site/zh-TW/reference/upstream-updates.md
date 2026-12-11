# 上游更新

MCP 連線期間，啟動器會在背景檢查正式版本，每個 Windows 使用者每天最多一次。GitHub 有較新的發行版本或 npm 有較新的 MCP 套件時，會顯示通知。在你建置並部署更新的封包之前，會繼續使用封包內的伺服器。

在解壓縮後的資料夾執行以下命令，可立即檢查兩個來源：

```powershell
& .\gputw-mcp.exe --check-updates | ConvertFrom-Json
```

通知區域選單也有 **「檢查官方更新」** 和 **「官方發行紀錄」**。

## 更新封包內的版本 {#update-the-bundled-release}

1. 先閱讀 [GPUtw 官方發行紀錄](https://github.com/GPUtw-ai/GPUtw-Skill/releases)，選定要打包的確切 GitHub 標籤和 npm 版本。在原始碼目錄預覽這組版本。以下用目前固定的 `v1.3.0` 和 `1.2.0` 為例。

   ```powershell
   .\update-upstream.ps1 -RepoTag v1.3.0 -McpVersion 1.2.0
   ```

2. 開啟命令列顯示的預覽資料夾，查閱產生的 `candidate-upstream.json` 和 `bundle-imports.txt`。套用候選版本前，請確認來源提交、獨立封包的匯入項目，以及內嵌相依套件的授權聲明。

   ```powershell
   .\update-upstream.ps1 -ReviewedManifest 'path\to\candidate-upstream.json'
   .\package-windows.ps1 -VerifyUpstream
   ```

3. 重新建置、執行桌面整合測試，再提交版本固定檔和必要的相容性修改。替換已安裝的封包前，先結束正在運作的 MCP 連線。
