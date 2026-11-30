# GPUtw API 整合助手 — Google Gemini CLI

> **V1.4.0** ｜ 適用 Google Gemini CLI ｜ 完整知識庫入口：[`SKILL.md`](./SKILL.md) ｜ 如有差異以 `SKILL.md` 為準

## 啟動指示

收到 GPUtw / gputw.ai / 台灣 GPU 雲 / `/vault` / `gputw_live_` / `gtv_live_` / 主權模型 API 相關需求時：
1. 讀取 `SKILL.md`（決策樹、AI 注意事項、快速參考、文件索引）
2. 依決策樹讀取對應 `guides/NN-*.md`；非 bash 語言再讀 `guides/lang-standards/<語言>.md`
3. 引用端點前先查 `references/endpoints.md`；需要欄位細節時瀏覽 `references/docs-site.md` 內的官方頁面
4. 需要可執行範例時以 `scripts/gputw_client.py` 或 `scripts/examples/*.sh` 為基底

> ⚠️ **語言強制規則**：無論文件語言為何，一律用使用者的提問語言全文回覆（英文問 → 英文答；中文問 → 中文答）。API 欄位、端點、狀態值與程式碼識別符不翻譯。

## 決策樹

**MCP 工具**
- 本工作階段有 gputw MCP 工具（`list-gpus`、`create-instance`、`get-instance-status`…）→ 直接呼叫，決策仍照本檔決策樹
- 沒有 → 照 `guides/00`–`11` 產生 curl / Python；安裝方式見 `guides/12-mcp.md`
- 工具未收錄：連接埠/exposures、API 金鑰管理、帳務、團隊、通知、預約 → 這些仍用 curl；對話模型用 OpenAI SDK
- 模型工具（`create-video`、`transcribe-audio`、`synthesize-speech`…）只在設定 `GPUTW_MODEL_KEY` 時出現，且會計費
- 輪詢用 `get-instance-status`；`delete-instance` 是 destructive；`exec-in-instance` 預設未註冊（需 `GPUTW_MCP_ALLOW_EXEC=1`）

**部署**
- 選型號：`GET /gpus/active`（公開）→ `id` 當 `catalogId`；`liveRentablePrice == null` / `demandStatus == 售罄` 表示沒空機
- 選機器：`GET /nodes/available?catalogId=…`（`catalog:read`）→ `availableGpus > 0` 的 `id` 當 `nodeId`；要大量讀 `/vault` 時 `fastVault: true` 優先
- 連結式 DGX 群組（`linkGroupSize` 不為 `null` 的型號）：`GET /nodes/link-offers` → `POST /instances/linked` 整組租用（見 `guides/02`、`guides/03`）
- 海外機房：`GET /gpus/foreign` → `GET /gpus/foreign/quote` → `create` 帶 `catalogId` + `region`；從機器分配起計費、停止會刪除 `/workspace`、需付費餘額（見 `guides/14`）
- `428 VAULT_SYNC_PENDING`：什麼都還沒建立、沒收費；問使用者要等，還是帶 `vaultSyncAck: true` 立即啟動（見 `guides/03`）
- 選範本：`GET /templates`（公開）→ `architectures[]` 必須含機器 `arch`（DGX Spark = `arm64`）
- 自訂映像：`customImage.dockerImage` 用明確 tag / digest、`sshEnabled` 或 Web UI 二選一，先 `POST /instances/validate-image`；就緒 = 對 `webUiPort`（或 22）的 TCP 連線成功
- `create` 沒有冪等鍵：回應遺失時不要盲目重送，先 `GET /instances` 對帳（見 `guides/03` §建立復原）
- 部署：`POST /instances/create` → `201`；輪詢 `GET /instances/{id}/status` 每 5 秒到 `RUNNING`；`FAILED` → `/logs?previous=1`
- 安全網：`create` 帶 `autoStopHours`（10 分鐘–30 天），之後 `PATCH /instances/{id}/auto-stop` 改 / 延長 / 取消；工作結尾在容器內 `gputw-shutdown`
- 結束：`POST /instances/stop`（可重啟）或 `POST /instances/delete`；清掉一堆 `STOPPED` / `FAILED` → `POST /instances/delete-stopped`
- 名稱：`create` 可帶 `name`（≤ 40 字，預設 `GPU N`），之後 `PATCH /instances/{id}/name`；純標籤，不能當冪等鍵
- 換自訂映像不放掉 GPU：`PUT /instances/{id}` 帶 `customImage`（另需 `instances:create`），同一台原地重新部署；要保留 `/workspace` 用控制台的「保留 /workspace」
- 只在控制台：私人網路（自己的機器互連，僅台灣機房）、Vault 資料夾同步、SSH 金鑰的範圍與期限、`/dev/shm` 即時調整
- `409 …under maintenance` / `maintenanceSince` 不為 `null`：機器維修中，不計費、資料保留，等它恢復

**監控與除錯**
- 用量：`GET /instances/{id}/resources`，`usage.source == none` 表示沒遙測（`null` ≠ 0）；OOM 風險看 `ramProgramBytes`（`ramBytes` 含檔案快取）；工作區磁碟看執行個體物件的 `diskUsedGb` / `diskLimitGb`（定期快照）
- 容器重啟：`POST /instances/{id}/pod/restart` 預設保留 `/workspace`，`keepWorkspace: false` 才清空
- 懷疑平台問題：https://gputw.ai/zh-TW/status
- 卡住：`/status` 的 `deployPhase` + `failureReason` → `/events` → `/logs?previous=1` → `/startup-log`
- 執行指令：`POST /instances/{id}/exec`，`command` 為 argv 陣列，需 `instances:exec`
- 全帳號：`GET /instances/active`；費用：`GET /instances/{id}/runs`；趨勢：`GET /instances/{id}/metrics?range=1h|6h|24h`

**Vault**
- 小檔：`POST /vault/upload?path=`（multipart）；大檔：分段上傳到 `https://upload.gputw.ai/api`（`chunkSize` 取自 session）
- 網址 / Hugging Face：`POST /vault/downloads`（`hf:<owner>/<repo>:<path>`；gated 用 `hfToken`）——只在 `api.gputw.ai`；`failed` 且 `error` 含 `retrying automatically` / `resuming` = 自動重試中，繼續輪詢
- CI：`Upload token` preset（只有 `vault:write`）；弄丟 `uploadId` → 用同樣的 `path`/`size`/`chunkSize`/`sha256` 再 `POST /vault/uploads` 會拿回原 session（`resumed: true`）
- 費用：`GET /vault/stats` 的 `storageNtdPerMonth`（已套級距）；餘額 ≤ 0 時 Vault 保留 10 天（從未付款 1 天）後永久刪除
- 兩台機器同時改同一檔：兩版都保留（`name (conflict …).ext`）；團隊共用：`/team-vault/<名稱>`
- 取回：`GET /vault/download?filename=`（支援 Range）、`GET /vault/download-zip?folder=`

**帳號**
- scope 不夠 → `403 API key missing required scope`；路由僅限瀏覽器 → `403 This endpoint is not available to API keys`
- 僅限控制台：SSH 金鑰、儲值、改密碼/Email、建/刪團隊、執行個體警示、admin
- `402` → 餘額不足一小時 → 控制台儲值；額度標示「限台灣 GPU」「限指定 GPU」見 `guides/09`

**主權模型 API**
- Base `https://models.gputw.ai/v1`（OpenAI 相容）；金鑰 `gtv_live_…`（控制台 → API 與模型 → 主權模型），不是 `gputw_live_`
- 對話 `gemma-4-26b-a4b` / `medgemma-1.5-4b`；影片 `minimax-h3`（`/v1/videos/generations` → 輪詢 → `/content`，保留 24 小時）；語音 `breeze-asr-25` / `breezyvoice`
- 錯誤格式 `{"error": {"code", "message", "retry_after"?}}`；價格不要自己報，指向控制台或 https://gputw.ai/zh-TW/models（見 `guides/13`）

**錯誤碼**
- `403` 且 body 不是 JSON 信封 → 沒帶 `User-Agent`（Cloudflare 1010）
- `401` 金鑰 ｜ `404` 在 `upload.gputw.ai` = 非傳輸路由 ｜ `409` 重查後重試 ｜ `428` Vault 同步中（問使用者）｜ `429` 退避 ｜ `504` exec 逾時

## 關鍵規則（必須遵守）

1. 只引用 `references/endpoints.md` 列出的端點；沒有的就說「未收錄」並指向 https://gputw.ai/zh-TW/docs
2. API 金鑰只放 `Authorization: Bearer` header，從環境變數 `GPUTW_API_KEY` 讀，不寫死、不記錄
3. 每個請求都帶 `User-Agent`（不假冒瀏覽器）
4. `instances:exec` 只給專用金鑰，不給共用 / 第三方自動化
5. 不嘗試程式登入或繞過僅限瀏覽器的路由；引導控制台
6. 等待用 `GET /instances/{id}/status` 每 5 秒並設逾時；不輪詢 `GET /instances`
7. 指標 `null` 不是 0；先看 `usage.source`
8. 不寫死 `chunkSize`、範本 UUID、catalog UUID
9. `upload.gputw.ai` 只打傳輸路由；`/vault/list`、`/stats`、`/downloads` 留在 `api.gputw.ai`
10. 不用 raw TCP/UDP 曝露無驗證的 Web UI
11. 流程結尾必定 `stop` / `delete`（`finally`），並提醒 `RUNNING` 持續扣點數；建議 `create` 時帶 `autoStopHours` 當安全網
12. 自訂映像不用 `:latest`；先 `validate-image`
13. `403` 不重試；`429` 依 `RateLimit-Reset` 退避；`402` 提示儲值
14. `/workspace` 不持久（停止、刪除、換映像都會清除；容器重啟預設保留）；要保留的放 `/vault`
15. 只描述公開 API 契約與官方文件內容，不描述內部架構
16. 生成的程式碼加註來源 URL 與日期，並列出所需 scopes / preset
17. MCP 工具不改變任何規則；工具清單沒有 `exec-in-instance` 是預設關閉，不是故障
18. `gputw_live_` 與 `gtv_live_` 是不同服務的金鑰，不混用；模型金鑰從 `GPUTW_MODEL_KEY` 讀
19. 收到 `428` 不自動帶 `vaultSyncAck` 重送；不自己報價格或額度金額

## 快速參考

- API base：`https://api.gputw.ai/api`；主權模型 API：`https://models.gputw.ai/v1`；傳輸主機：`https://upload.gputw.ai/api`（探測 `/health`）；SSH：`ssh pod-<instance-id>@ssh.gputw.ai -p 2222`；Web UI：`https://<port>-<instance-id>.gputw.ai`；raw：`tcp.gputw.ai` / `udp.gputw.ai`
- 信封：`{ "success": true, "data": …, "error": null }` / `{ "success": false, "data": null, "error": "…" }`
- Presets：`readonly`（catalog:read, instances:read, profile:read, vault:read, billing:read, notifications:read）｜ `deploy`（catalog:read, instances:read, instances:create）｜ `operator`（instances:read, instances:manage, ports:manage）｜ `Upload token`（vault:write）｜ `full`（全部，含 instances:exec）
- 狀態：`DEPLOYING` → `RUNNING` → `STOPPED` / `FAILED` / `TERMINATED`；`INSUFFICIENT_FUNDS`；`deployPhase`（僅 `DEPLOYING` 時有值）: `SCHEDULING` / `PREPARING` / `PREPARING_IMAGE` / `PULLING_IMAGE` / `STARTING` / `RUNNING`，異常 `CONFIG_ERROR` / `START_FAILED` / `CRASH_LOOP`
- 限制：部署需餘額 ≥ 一小時；自動停止 10 分鐘–30 天；機器依 GPU 數共用（沒空 GPU → `409`）；連接埠 `1024–65535` 排除 `2222`, `6443`, `9000–9999`；exec `timeoutMs` ≤ 120000；logs `tail` ≤ 2000；上傳單檔 ≤ 2 TB；同時下載 ≤ 3
- 驗證載入：「GPUtw API key 的前綴是什麼？」→ `gputw_live_`

## 即時 API 規格

`guides/` 的表格是快照（各檔標頭註明日期，最新 2026-12）。回答欄位、限制、費用或最新行為前，先瀏覽 `references/docs-site.md` 對應的 https://gputw.ai/en/docs/… 或 /zh-TW/docs/… 頁面；無法瀏覽時以 guides 回答並告知開發者附上 URL。官方頁面也沒有的端點 → 明說「未收錄」，不要猜。
搜尋策略：搜尋 `site:gputw.ai/docs` + 主題（例如 `site:gputw.ai/docs vault upload`）。
