繁體中文 ｜ [English](./README.en.md)

# @gputw/mcp-server

**GPUtw** GPU 雲（[gputw.ai](https://gputw.ai)）的官方 [MCP](https://modelcontextprotocol.io) 伺服器。從任何 MCP 客戶端部署與管理 GPU 執行個體、讀取即時用量與日誌、把模型搬進 `/vault`、租用海外機房，並（選用）呼叫主權模型 API 生成影片與語音。

> **穩定版 `1.4.0`**。隨 [GPUtw Skill](https://github.com/GPUtw-ai/GPUtw-Skill) 一起發佈；工具背後的整合指南都在 Skill 裡。

## 安裝

**Claude Code**：外掛會同時安裝本伺服器與知識型 Skill，並把 API 金鑰存在安全儲存區。

```
/plugin marketplace add GPUtw-ai/GPUtw-Skill
/plugin install gputw@gputw
```

或只裝伺服器。repo 內附已建置好的單檔 bundle，clone 下來用 `node` 就能跑（不需要 `npm install`）：

```bash
git clone https://github.com/GPUtw-ai/GPUtw-Skill.git ~/.gputw-skill
claude mcp add gputw -s user -e GPUTW_API_KEY=gputw_live_xxx -- node ~/.gputw-skill/mcp/dist/stdio.mjs

# 或用 npm，不需 clone
claude mcp add gputw -s user -e GPUTW_API_KEY=gputw_live_xxx -- npx -y @gputw/mcp-server@latest
```

**其他客戶端**（Claude Desktop、Cursor、VS Code、Windsurf、Codex、Gemini CLI）。以下用 npm；用 clone 的話改成 `"command": "node"` 加上 `mcp/dist/stdio.mjs` 的絕對路徑：

```json
{
  "mcpServers": {
    "gputw": {
      "command": "npx",
      "args": ["-y", "@gputw/mcp-server@latest"],
      "env": { "GPUTW_API_KEY": "gputw_live_xxx" }
    }
  }
}
```

金鑰在 GPUtw 控制台 → **API 金鑰** 建立。用最小權限的 preset：只看用 `readonly`、部署用 `deploy`、停止 / 重啟用 `operator`、CI 上傳用 **Upload token**（只有 `vault:write`）。

## 更新

- **Claude Code 外掛**：`/plugin marketplace update gputw`，再到 `/plugin` → **Installed** → `gputw` → **Update now**（或在 shell 執行 `claude plugin update gputw@gputw`），然後 `/reload-plugins` 或開新 session。GitHub 來源的外掛預設不會自動更新，可在 `/plugin` → **Marketplaces** → `gputw` → **Enable auto-update** 開啟。
- **clone 安裝**：`git -C ~/.gputw-skill pull`，然後重啟客戶端（Claude Code 在 `/mcp` 重新連線）。
- **npm（`npx -y @gputw/mcp-server@latest`）**：重啟客戶端即可。若一直跑到舊版，改成明確版本（例如 `@gputw/mcp-server@1.4.0`），更新時再改版號。
- **確認版本**：initialize 握手回應的 `serverInfo.version`。變更紀錄見 [GitHub Releases](https://github.com/GPUtw-ai/GPUtw-Skill/releases)。

## 環境變數

| 變數 | 預設 | 用途 |
|---|---|---|
| `GPUTW_API_KEY` | — | 除了公開目錄以外都需要 |
| `GPUTW_API_BASE` | `https://api.gputw.ai/api` | 一般不用改 |
| `GPUTW_TRANSFER_BASE` | `https://upload.gputw.ai` | 大檔傳輸主機；探測不到會自動退回主站 |
| `GPUTW_MCP_ALLOW_EXEC` | 未設 | 設 `1` 才會註冊 `exec-in-instance` |
| `GPUTW_MODEL_KEY` | 未設 | 主權模型 API 金鑰（`gtv_live_…` / `gtv_test_…`）。設定後才會註冊模型工具 |
| `GPUTW_MODEL_BASE` | `https://models.gputw.ai/v1` | 一般不用改 |

## 工具

預設 **26 個**；設定 `GPUTW_MODEL_KEY` 後再加 **7 個**；`exec-in-instance` 需另外開啟。

- **目錄**：`list-gpus`、`list-available-nodes`、`list-templates`、`get-deploy-options`
- **執行個體**：`create-instance`（可帶 `name`、`autoStopHours` / `autoStopAt`、`vaultSyncAck`；海外機房用 `catalogId` + `region`）、`set-instance-auto-stop`、`rename-instance`、`stop-instance`、`delete-instance`、`delete-stopped-instances`、`restart-instance`、`restart-container`、`switch-instance-image`
- **即時狀態**：`list-instances`、`get-instance-status`、`get-instance-resources`、`get-instance-metrics`、`get-instance-logs`、`get-instance-events`
- **Vault**：`list-vault`、`get-vault-stats`、`upload-to-vault`、`download-model-to-vault`、`list-vault-downloads`
- **海外機房**：`list-overseas-gpus`、`get-overseas-quote`
- **主權模型 API**（需 `GPUTW_MODEL_KEY`）：`list-models`、`create-video`、`get-video`、`download-video`、`cancel-video`、`transcribe-audio`、`synthesize-speech`
- **選用**：`exec-in-instance`（root shell；需 `GPUTW_MCP_ALLOW_EXEC=1` **且**金鑰有 `instances:exec`）

部署順序：`list-gpus` → `list-available-nodes`（帶第一步的 `catalogId`）→ `list-templates` → `create-instance`（帶機器 `id` 當 `nodeId`）→ 用 `get-instance-status` 輪詢到 `RUNNING`。

尚未收錄（請用 REST API）：連接埠與 exposures、API 金鑰管理、帳務、團隊、通知、預約。對話模型請直接用任何 OpenAI SDK（base URL `https://models.gputw.ai/v1`）。

## 值得知道

- **`RUNNING` 就在計費。** 結束一定 `stop-instance` 或 `delete-instance`，部署時建議帶 `autoStopHours` 當安全網。
- **`stop-instance`、`delete-instance`、`switch-instance-image` 都會清除 `/workspace`**；`restart-container` 預設保留。`/vault` 都不受影響。
- **`428 VAULT_SYNC_PENDING`**：什麼都還沒建立、沒收費。問使用者要等一下再送，還是帶 `vaultSyncAck: true` 立即啟動。
- **海外機房**從機器分配起計費，停止會刪除 `/workspace`，需要付費餘額。
- **讀 `get-instance-resources` 先看 `usage.source`**：`none` 代表沒有遙測、所有指標為 `null`，不是閒置。判斷 OOM 風險看 `ramProgramBytes`。
- **每次開機都要從 `/vault` 載入大檔的工作，優先選 `fastVault: true` 的機器。**
- **模型工具會花錢**：`create-video`、`transcribe-audio`、`synthesize-speech` 依用量從 GPUtw 餘額扣款。
- **回應經過投影**：只回傳做決定需要的欄位，不浪費模型的上下文。
- **錯誤會翻成可行動的訊息**：缺哪個 scope、餘額不足、機器被搶、或回應不是 GPUtw 信封（請求根本沒到 API，通常是缺 `User-Agent`）。
- **金鑰不落地**：只從環境變數讀；回傳文字裡的 `gputw_live_…`、`gtv_live_…`、`gtv_test_…` 一律遮蔽。
