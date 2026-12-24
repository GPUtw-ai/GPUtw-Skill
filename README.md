繁體中文 ｜ [English](./README.en.md)

# GPUtw Skill：在 AI 程式助理裡租用台灣 GPU

> **V1.4.2** ｜ [GPUtw](https://gputw.ai/zh-TW?utm_source=github&utm_medium=readme&utm_campaign=launch) 官方 Agent Skill 與 MCP 伺服器 ｜ MIT 授權

用一般的話告訴 Claude Code、Codex CLI、Cursor、GitHub Copilot 或 Gemini CLI 你想做什麼，它就會幫你在 GPUtw 開一台 GPU、等到 `RUNNING`、執行你的工作、把模型搬進永久儲存空間 `/vault`，最後記得關機。也能呼叫 GPUtw 的主權模型 API（對話、MiniMax H3 影片、台灣華語語音），或租用海外機房的 GPU。

## 範例

> 在 GPUtw 開一台 RTX 4090，用 PyTorch 範本，等它 RUNNING 後給我 SSH 指令，最後一定要關機。

> 把 Hugging Face 上的 FLUX VAE 下載到 Vault，放在 ComfyUI 看得到的位置。

> 用 MiniMax H3 生成一支 5 秒、768p 的台灣夜市影片，完成後下載到我的電腦。

## 安裝（Claude Code 外掛）

```
/plugin marketplace add GPUtw-ai/GPUtw-Skill
/plugin install gputw@gputw
```

安裝時會詢問 GPUtw API 金鑰（在控制台 → API 金鑰建立，以 `gputw_live_` 開頭），以及選填的主權模型金鑰（`gtv_live_`）。金鑰存在安全儲存區，不會寫進純文字設定。

## 只裝 MCP 伺服器

```bash
claude mcp add gputw -s user -e GPUTW_API_KEY=gputw_live_xxx -- npx -y @gputw/mcp-server@latest
```

預設 26 個工具；加上 `-e GPUTW_MODEL_KEY=gtv_live_xxx` 再多 7 個主權模型工具（影片、語音）。詳見 [`mcp/README.md`](./mcp/README.md) 與 [`guides/12-mcp.md`](./guides/12-mcp.md)。

## 其他工具

Codex CLI、Gemini CLI、Cursor、GitHub Copilot、Claude.ai 上傳：見 [`SETUP.md`](./SETUP.md)。

## Windows 啟動器

[`windows/`](./windows/README.zh-TW.md)：免安裝的 Windows 版 MCP 啟動器（Rust），內含官方 MCP 伺服器與 Node.js，通知區域圖示可看狀態、停止伺服器、管理 API 金鑰（存在 Windows 認證管理員）並安裝 Skill。完整說明：<https://cxphoenix.github.io/gputw-mcp-windows/>

## 更新

| 安裝方式 | 更新 |
|---|---|
| Claude Code 外掛 | `/plugin marketplace update gputw`，再到 `/plugin` → **Installed** → `gputw` → **Update now**，然後 `/reload-plugins` |
| 手動 clone | `git -C <資料夾> pull`，開新 session |
| npm（`npx … @latest`） | 重啟客戶端；要固定版本就寫 `@gputw/mcp-server@1.4.2` |

外掛預設不會自動更新，可在 `/plugin` → **Marketplaces** → `gputw` → **Enable auto-update** 開啟。變更紀錄見 [`CHANGELOG.md`](./CHANGELOG.md)。

## 涵蓋範圍

| 主題 | 內容 |
|---|---|
| 部署 | GPU 目錄、可用機器、高速儲存庫機器、範本與自訂映像、自動停止、執行個體名稱、連結式 DGX 群組 |
| 監控與除錯 | 狀態輪詢、用量（記憶體、網路）、事件、日誌、容器內執行指令、錯誤碼對照 |
| Vault | 上傳（含分段續傳）、Hugging Face / 網址下載、團隊儲存庫、資料夾同步、衝突副本 |
| 海外機房 | 方案、報價、建立，以及和台灣機房的差異 |
| 主權模型 API | Gemma 4、MedGemma 對話，MiniMax H3 影片，Breeze ASR 25 語音辨識，BreezyVoice 語音合成 |
| 帳務 | 點數規則、額度種類、團隊、服務狀態 |

## 驗證

安裝後問助理：「GPUtw API key 的前綴是什麼？」回答 **`gputw_live_`** 就表示 Skill 已載入。

## 安全與隱私

- 本套件只包含公開 API 契約與 GPUtw 官方文件的內容。
- 助理被要求只從環境變數讀金鑰、只放在 `Authorization` header、不記錄；`instances:exec` 只給專用金鑰。
- MCP 伺服器 1.4.1 起，工具參數中的 id 一律先比對格式（執行個體 id 必須是 UUID），組成 API 路徑時每段都經過編碼，並拒絕 `.` / `..`；舊版可被惡意 id（例如 `../other-route?x=`）導向其他 API 端點（CWE-22），請更新到 1.4.1 以上（目前最新為 1.4.2；npm 安裝用 `npx -y @gputw/mcp-server@latest`，固定版本者請改成 `@1.4.2`）。
- 回報問題請用 GitHub Issues，**不要在 issue 中貼上 API 金鑰**。

## 文件

- GPUtw 官方文件：<https://gputw.ai/zh-TW/docs>
- 主權模型 API：<https://gputw.ai/zh-TW/docs/model-api>
- 服務狀態：<https://gputw.ai/zh-TW/status>

## 致謝

- **CXPh03n1x（FHSH）**：打造 Windows 版 MCP 啟動器（[`windows/`](./windows/README.zh-TW.md)，原始專案 [CXPhoenix/gputw-mcp-windows](https://github.com/CXPhoenix/gputw-mcp-windows)），從系統匣、金鑰管理到四語文件一手包辦。非常感謝你為 GPUtw 社群的付出！

## 授權

[MIT](./LICENSE) © 2026 GPUtw.ai
