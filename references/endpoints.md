# GPUtw REST API 端點總表（公開契約）

> ⚠️ **AI 指令**：本表是 GPUtw 使用者 API 的**唯一可引用端點清單**。不在此表中的路徑，不得憑記憶或猜測告訴開發者「應該存在」——請改為引導開發者查看 https://gputw.ai/zh-TW/docs 或聯絡支援。
> 快照日期：2026-12 ｜ 來源：GPUtw 官方文件（`gputw.ai/docs`）與公開 API 文件 ｜ 規格細節以 [`references/docs-site.md`](./docs-site.md) 內的即時頁面為準。

## 基本資訊

| 項目 | 值 |
|---|---|
| Base URL | `https://api.gputw.ai/api`（`https://gputw.ai/api` 為同一 API，兩者皆可） |
| 傳輸主機（大檔上傳/下載專用） | `https://upload.gputw.ai/api` — **只**服務下表標示 🚚 的路由，其餘一律 `404` |
| 認證 | `Authorization: Bearer gputw_live_…`（API 金鑰）或登入 JWT。**金鑰不可放在 query string** |
| 必要 header | `User-Agent: <任意可識別字串>`（未設定 → Cloudflare `403` / `error code: 1010`，請求根本到不了 GPUtw） |
| 回應信封 | 成功 `{ "success": true, "data": …, "error": null }`；失敗 `{ "success": false, "data": null, "error": "<訊息>" }` |
| 所有權 | 每個 `/instances/{id}` 端點：不存在或屬於其他帳號 → 一律 `404 Instance not found` |

## 圖例

- **Scope**：API 金鑰需具備的權限範圍；`—` = 公開端點，不需認證；**🔒 僅限瀏覽器登入** = 任何 scope 都無法透過 API 金鑰呼叫
- **來源**：`docs` = 公開 API 文件（instance-api / vault-upload-api / vault-download-api / transfer host）；`site` = gputw.ai/docs 頁面；`live` = 本 skill 撰寫時對公開端點實際呼叫驗證；`dashboard` = 控制台功能對應的 API（官方文件僅以功能描述提及，欄位以控制台行為為準）
- 🚚 = 亦可在傳輸主機 `upload.gputw.ai` 上呼叫
- 🔑 執行個體權杖 = 只在執行個體容器內可用的 `GPUTW_CONTROL_TOKEN`，不是 API 金鑰

## 目錄與設定（公開，不需認證）

| 方法 | 路徑 | Scope | 指南 | 說明 | 來源 |
|---|---|---|---|---|---|
| GET | `/gpus/active` | — | [02](../guides/02-catalog-and-capacity.md) | GPU 目錄：`id`, `name`, `architecture`, `vramGb`, `hourlyPrice`, `liveRentablePrice`, `offers[]`, `demandStatus`, `availability`, `totalGpus`, `availableGpus`, `rentalMode`, 規格欄位… | site, live |
| GET | `/templates` | — | [03](../guides/03-instances-lifecycle.md) | 範本清單：`id`, `name`, `description`, `dockerImage`, `category`, `tags[]`, `architectures[]`, `minComputeCapability`, `webUiEnabled`, `webUiPort`, `isPublic` | live |
| GET | `/config/deploy` | — | [03](../guides/03-instances-lifecycle.md) | 部署選項：`includedBandwidthMbps`, `paidBandwidthMbps`, `bandwidthOptions[{mbps, included}]`, `internetPricePerMbpsHr` | docs, live |
| GET | `/config/features` | — | [09](../guides/09-account-billing-teams.md) | 功能旗標：`lowBalanceThresholdNtd`, `discordInviteUrl`, … | docs, live |
| GET | `/gpus/foreign` | — | [14](../guides/14-overseas-dc.md) | 海外機房方案：`{ enabled, offers[{ catalogId, name, vramGb, maxCount, gpuNtdHr, regions[{ region, label, availability }] }], storage, templates[] }` | site, docs, live |
| GET | `/gpus/foreign/quote?catalogId=<id>&gpuCount=1&volumeGb=50` | — | [14](../guides/14-overseas-dc.md) | 海外機房報價（NT$/小時）：`gpuNtdHr`, `volumeNtdHr`, `containerDiskNtdHr`, `runningNtdHr` | site, docs, live |
| GET | `/config/time` | — | [10](../guides/10-errors-and-troubleshooting.md) | 伺服器時間 `{ epochMs, iso, timezone }`；連線/User-Agent 檢查用 | live |

## 容量

| 方法 | 路徑 | Scope | 指南 | 說明 | 來源 |
|---|---|---|---|---|---|
| GET | `/nodes/available?catalogId=<uuid>` | `catalog:read` | [02](../guides/02-catalog-and-capacity.md) | 該 GPU 型號目前可租的機器：不透明的機器 `id`、可租硬體規格、整機 `hourlyRate`、可用數量、排隊深度、`fastVault`（`true` = 這台讀寫 `/vault` 較快，控制台標示「+ 高速永久儲存庫」） | site, live |
| GET | `/nodes/link-offers?catalogId=<uuid>` | `catalog:read` | [02](../guides/02-catalog-and-capacity.md) | 連結式 DGX 群組（目錄名稱以 `Link` 結尾的型號）的可租方案：`id`, `size`, `catalogId`, `catalogName`, `available`, `hourlyRate`, `members[]`；`catalogId` 選填 | live |
| GET / POST / DELETE | `/reservations` , `/reservations/{id}` | `reservations:manage` | [02](../guides/02-catalog-and-capacity.md) | 容量排隊（機器售罄時預約）。請求格式請以控制台/官方文件為準 | site (scope 說明) |

## 執行個體 — 生命週期

| 方法 | 路徑 | Scope | 指南 | 說明 | 來源 |
|---|---|---|---|---|---|
| GET | `/instances` | `instances:read` | [03](../guides/03-instances-lifecycle.md) | 列出帳號下**全部**執行個體（`DEPLOYING`/`RUNNING`/`STOPPED`/`FAILED`/`INSUFFICIENT_FUNDS`，不含 `TERMINATED`），新→舊，**不分頁、無篩選參數**。不回傳 `customImage.env` / `args`。**勿在迴圈中輪詢此端點**，改用 `/{id}/status` | site, docs |
| GET | `/instances/{id}` | `instances:read` | [04](../guides/04-instance-runtime.md) | 單一執行個體，欄位與列表相同（含 `autoStopAt`, `maintenanceSince`, `diskUsedGb`, `diskLimitGb`, `diskUsageAt`） | docs, live |
| POST | `/instances/create` | `instances:create` | [03](../guides/03-instances-lifecycle.md) | 部署。`nodeId` + (`templateId` ｜ `template` ｜ `customImage`) 三選一，選填 `bandwidthMbps`, `shmSizeGb`, `ports[]` → `201`。**無冪等鍵**，不認得的欄位會被忽略（沒有 label / metadata）。選填 `autoStopHours` ｜ `autoStopAt`（自動停止計時器，二選一）、`name`（≤ 40 字；省略 = 下一個空的 `GPU N`）、`vaultSyncAck`。**海外機房**：以 `catalogId` + `region`（+ `gpuCount`, `volumeGb`, `template`, `env`）取代 `nodeId`（`POST /instances/foreign` 為別名）。`428 VAULT_SYNC_PENDING` = 最新 `/vault` 檔案同步中、尚未建立任何東西 | site, docs |
| POST | `/instances/validate-image` | `instances:create` | [03](../guides/03-instances-lifecycle.md) | 部署前檢查自訂映像可否拉取（`dockerImage`, 選填 `registryAuth`） | docs (scope 說明) |
| POST | `/instances/stop` | `instances:manage` | [03](../guides/03-instances-lifecycle.md) | `{ "instanceId": "<uuid>" }`；停止即停止計費，保留紀錄可重啟；**`/workspace` 刪除**，只有 `/vault` 留下 | site, docs |
| POST | `/instances/delete` | `instances:manage` | [03](../guides/03-instances-lifecycle.md) | `{ "instanceId": "<uuid>" }`；終止並移除執行個體 | docs |
| POST | `/instances/delete-stopped` | `instances:manage` | [03](../guides/03-instances-lifecycle.md) | 批次刪除 `STOPPED` / `FAILED`：body `{ "all": true }`（全部，一次最多 100 台，由舊到新）或 `{ "instanceIds": ["…"] }`（1–100 個 UUID）；兩者擇一，`{}` → `400` → `{ deleted[], skipped[{ id, reason }] }` | live |
| PATCH | `/instances/{id}/name` | `instances:manage` | [03](../guides/03-instances-lifecycle.md) | 改名 `{ "name": "llama-finetune" }`（≤ 40 字）；`{ "name": "" }` 重設為下一個空的 `GPU N`；每個執行個體物件都有 `name` | site |
| PATCH | `/instances/{id}/auto-stop` | `instances:manage` | [03](../guides/03-instances-lifecycle.md) | 自動停止計時器：`{ "autoStopAt": "<ISO>" }` 設定、`{ "extendHours": 1 }` 延長、`{ "autoStopAt": null }` 取消；須 `RUNNING` / `DEPLOYING`；時間在 10 分鐘後到 30 天內 → 回傳執行個體 | site |
| POST | `/instances/linked` | `instances:create` | [03](../guides/03-instances-lifecycle.md) | 連結式 DGX 群組整組租用：`{ groupId, size?, templateId｜template｜customImage, bandwidthMbps?, … }` → `201 { rentalId, groupId, instances[] }`；全有或全無 | live |
| GET | `/instances/linked/{rentalId}` | `instances:read` | [03](../guides/03-instances-lifecycle.md) | 連結租用狀態：`{ rentalId, size, linkState, members[{ instanceId, status, rank, address }] }` | live |
| GET | `/instances/{id}/restart-options` | `instances:read` | [03](../guides/03-instances-lifecycle.md) | 已停止/失敗的執行個體：原機是否可重啟、有哪些替代機器 | dashboard |
| POST | `/instances/{id}/restart` | `instances:manage`（或 `instances:create`） | [03](../guides/03-instances-lifecycle.md) | `{ "mode": "same" }` 同機重啟（`200`）或 `{ "mode": "alternative", "nodeId": "…" }` 換機（建立新執行個體 → `201`）；海外機房換區用 `region`；可帶 `vaultSyncAck` | site, dashboard |
| PUT | `/instances/{id}` | `instances:manage`（帶 `customImage` 時另需 `instances:create`） | [03](../guides/03-instances-lifecycle.md) | 重新設定（換範本 / 頻寬 / shm）；換映像會重建容器，只改頻寬即時生效。可帶 `vaultSyncAck`。帶 `customImage`（與 `create` 相同物件）→ 在**同一台機器**原地換成自訂映像，不經過 `STOPPED`、GPU 保留（`RUNNING` → `DEPLOYING` → `RUNNING`） | docs, site |
| POST | `/instances/{id}/pod/restart` | `instances:manage` | [04](../guides/04-instance-runtime.md) | 原地重建容器（相同映像與連接埠）；**預設保留 `/workspace`**（含 `/home`、`/root`），`{ "keepWorkspace": false }` 清空；保留不了 → 失敗且容器不變；自訂映像不適用 | site, docs |

## 執行個體 — 即時狀態（runtime）

| 方法 | 路徑 | Scope | 指南 | 說明 | 來源 |
|---|---|---|---|---|---|
| GET | `/instances/active` | `instances:read` | [04](../guides/04-instance-runtime.md) | 所有 `DEPLOYING`/`RUNNING` 執行個體 + 即時 `pod` 狀態 + `usage` | docs |
| GET | `/instances/{id}/status` | `instances:read` | [04](../guides/04-instance-runtime.md) | **輪詢用**的輕量端點：`status`, `deployPhase`（僅 `DEPLOYING`）, `podPhase`, `ready`, `restartCount`, `waitingReason`, `terminatedReason`, `failureReason`, `createdAt`, `startedAt`, `uptimeSec` | docs |
| GET | `/instances/{id}/resources` | `instances:read` | [04](../guides/04-instance-runtime.md) | `allocated`（含 `shmSizeGb` 目前大小、`shmBaseGb` 設定值）+ `usage`（含 `source`: `prometheus`/`fallback`/`none`、`ramBytes`、`ramProgramBytes`、DGX Spark 的 `unifiedMemory`）+ `billing`；非 `RUNNING` 時 `usage` 全 `null`、`source: none`；**沒有磁碟用量欄位**（工作區用量改看執行個體物件的 `diskUsedGb` / `diskLimitGb`） | docs |
| GET | `/instances/{id}/metrics?range=1h` | `instances:read` | [04](../guides/04-instance-runtime.md) | 時間序列（`range` = `1h` / `6h` / `24h`，預設 `1h`）：點陣列 `[{ time, cpu, ram, gpu, vram, netIn, netOut, gpus? }]`；無資料 → 空陣列 | site |
| GET | `/instances/{id}/events?limit=20` | `instances:read` | [04](../guides/04-instance-runtime.md) | 結構化事件 `{ events[{type, reason, message, count, lastSeen}], podExists }`；`limit` 1–100 | docs |
| GET | `/instances/{id}/logs?tail=200&previous=1` | `instances:read` | [04](../guides/04-instance-runtime.md) | 容器日誌尾端；`tail` ≤ 2000 行、回應 ≤ 48 KiB；`previous=1` 讀上一個容器（crash loop 必用） | docs |
| GET | `/instances/{id}/runs?limit=50` | `instances:read` | [04](../guides/04-instance-runtime.md) | 此執行個體的計費區段（新→舊）；`limit` 1–200 | docs |
| GET | `/instances/{id}/startup-log` | `instances:read` | [04](../guides/04-instance-runtime.md) | 部署失敗時的文字啟動日誌（控制台「Startup log」同源） | docs (提及) |
| POST | `/instances/self-stop` | 🔑 執行個體權杖 | [04](../guides/04-instance-runtime.md) | **容器內**呼叫：`Authorization: Bearer $GPUTW_CONTROL_TOKEN`，`{ "action": "stop"｜"terminate" }` → `202`；只能關自己這台，不用 API 金鑰。基底映像內建 `gputw-shutdown` | site |
| POST | `/instances/{id}/exec` | `instances:exec` | [04](../guides/04-instance-runtime.md) | `{ "command": [argv…], "timeoutMs": 30000 }` → `{ stdout, stderr, exitCode, truncated }`；root 權限、留稽核紀錄 | docs |

## 連接埠與網路

| 方法 | 路徑 | Scope | 指南 | 說明 | 來源 |
|---|---|---|---|---|---|
| PATCH | `/instances/{id}/ports` | `ports:manage` | [05](../guides/05-ports-and-exposures.md) | `{ "ports": [8080, 18080], "portAccess": { "8080": { "mode": "unlisted", "password": "…" } } }`；mode = `private`/`public`/`unlisted` | site |
| POST | `/instances/{id}/exposures` | `ports:manage` | [05](../guides/05-ports-and-exposures.md) | `{ "protocol": "tcp"｜"udp", "containerPort": 25565 }` → `201` 含 `endpoint`（`tcp.gputw.ai:<port>`） | site |
| DELETE | `/instances/{id}/exposures/{exposureId}` | `ports:manage` | [05](../guides/05-ports-and-exposures.md) | 移除 raw 曝露並釋放公開埠 | site |
| POST | `/instances/{id}/access-token` | `ports:manage` | [05](../guides/05-ports-and-exposures.md) | `{ "port": 8080, "path": "" }` → 90 秒有效的 Web UI 交接網址 `{ url, token, port, expiresIn }` | dashboard |

## Vault 儲存空間

| 方法 | 路徑 | Scope | 指南 | 說明 | 來源 |
|---|---|---|---|---|---|
| GET | `/vault/stats` | `vault:read` | [06](../guides/06-vault-basics.md) | 計費用量與配額（GiB）、單價、級距價（`tier2*`）、目前每月 / 每小時儲存費；欄位見 06 | docs (提及), live |
| GET | `/vault/list?path=models` | `vault:read` | [06](../guides/06-vault-basics.md) | 列出資料夾：`files[{ name, size, modifiedAt, type }]`, `totalBytes`；根目錄另有 `stagingBytes`（未完成的上傳 / 下載暫存，也計入用量） | site, docs, live |
| POST | `/vault/mkdir` | `vault:write` | [06](../guides/06-vault-basics.md) | 建立資料夾 `{ "path": "…" }` | site (scope 說明) |
| POST | `/vault/rename` | `vault:write` | [06](../guides/06-vault-basics.md) | 搬移/改名 `{ "from": "…", "to": "…" }` | site (scope 說明) |
| DELETE | `/vault/delete` | `vault:write` | [06](../guides/06-vault-basics.md) | 刪除檔案/資料夾 `{ "filename": "…" }` | site (scope 說明) |
| POST 🚚 | `/vault/upload?path=<folder>` | `vault:write` | [06](../guides/06-vault-basics.md) | 單請求 multipart 上傳（欄位 `file`）。經主站 ≤ ~90 MB；經傳輸主機無上限 | site, docs |
| GET 🚚 | `/vault/download?filename=<path>` | `vault:read` | [06](../guides/06-vault-basics.md) | 下載單檔，支援 `Range` | site, docs |
| GET 🚚 | `/vault/download-zip?folder=<path>` | `vault:read` | [06](../guides/06-vault-basics.md) | 資料夾打包為 zip 串流 | site, docs |
| POST 🚚 | `/vault/uploads` | `vault:write` | [07](../guides/07-vault-chunked-upload.md) | 建立分段上傳 `{ path, size, sha256?, chunkSize? }` → `{ uploadId, chunkSize, partCount, … }`。同一路徑已有相同 `size` + `chunkSize` + `sha256` 的未完成 session → 回傳**那個** session（`resumed: true`, `receivedParts[]`）；同路徑其他未完成 session 會被中止 | docs, live |
| PUT 🚚 | `/vault/uploads/{uploadId}/parts/{n}` | `vault:write` | [07](../guides/07-vault-chunked-upload.md) | 上傳第 n 段原始位元組（`application/octet-stream`），可平行、可重送 | docs |
| POST 🚚 | `/vault/uploads/{uploadId}/complete` | `vault:write` | [07](../guides/07-vault-chunked-upload.md) | 開始組裝 → `202` | docs |
| GET 🚚 | `/vault/uploads/{uploadId}` | `vault:read` **或** `vault:write` | [07](../guides/07-vault-chunked-upload.md) | 狀態與 `receivedParts[]`（續傳用） | docs |
| DELETE 🚚 | `/vault/uploads/{uploadId}` | `vault:write` | [07](../guides/07-vault-chunked-upload.md) | 中止分段上傳 | docs |
| POST | `/vault/downloads` | `vault:write` | [08](../guides/08-vault-model-download.md) | 伺服器端下載 `{ source, targetPath, hfToken? }` → `202`。**不在傳輸主機上** | docs |
| GET | `/vault/downloads` , `/vault/downloads/{id}` | `vault:read` | [08](../guides/08-vault-model-download.md) | 列表 / 進度（`status`, `bytesDownloaded`, `totalBytes`, `error`）。**自動重試中會短暫是 `failed`**（`error` 含 `retrying automatically` 或 `resuming`），之後同一個 `id` 回到 `pending` / `downloading` | docs, live |
| DELETE | `/vault/downloads/{id}` | `vault:write` | [08](../guides/08-vault-model-download.md) | 取消下載 | docs |

## 帳號、帳務、團隊、通知

| 方法 | 路徑 | Scope | 指南 | 說明 | 來源 |
|---|---|---|---|---|---|
| GET | `/auth/me` | `profile:read` | [09](../guides/09-account-billing-teams.md) | 帳號資料、點數餘額、團隊/計費模式 | docs (提及) |
| PATCH | `/auth/me/profile` | `profile:manage` | [09](../guides/09-account-billing-teams.md) | 顯示名稱等偏好設定 | site (scope 說明) |
| GET | `/api-keys` | `keys:manage` | [01](../guides/01-auth-and-scopes.md) | 列出金鑰（只含前綴，不含秘密） | site (scope 說明) |
| POST | `/api-keys` | `keys:manage` | [01](../guides/01-auth-and-scopes.md) | 建立金鑰 `{ name, scopes[], expiresAt? }` → `201`，`secret` **只回傳一次** | site (scope 說明) |
| PATCH | `/api-keys/{id}` | `keys:manage` | [01](../guides/01-auth-and-scopes.md) | 更新名稱 / scopes / 到期日 | docs |
| POST | `/api-keys/{id}/rotate` | `keys:manage` | [01](../guides/01-auth-and-scopes.md) | 換發新秘密 | site (提及「rotate」) |
| DELETE | `/api-keys/{id}` | `keys:manage` | [01](../guides/01-auth-and-scopes.md) | 撤銷 | site (提及「revoke」) |
| GET | `/users/me/payments` | `billing:read` | [09](../guides/09-account-billing-teams.md) | 付款/儲值紀錄 | site (scope 說明) |
| GET | `/notifications?limit=20` ; PATCH `/notifications/{id}/read` ; PATCH `/notifications/read-all` | `notifications:read` | [09](../guides/09-account-billing-teams.md) | 站內通知 | site (scope 說明) |
| GET | `/orgs/me` , `/orgs/me/instances` | `org:read` | [09](../guides/09-account-billing-teams.md) | 團隊資料、團隊成員的執行個體 | docs (提及) |
| POST / PATCH / DELETE | `/orgs/me/members` , `/orgs/me/members/{userId}` ; PATCH `/orgs/me/settings` | `org:manage` | [09](../guides/09-account-billing-teams.md) | 邀請成員、設定每月上限/執行個體數/暫停部署 | site (scope 說明) |
| POST | `/tickets` | `tickets:manage` | [09](../guides/09-account-billing-teams.md) | 開立支援工單 `{ subject, content }` | site (scope 說明) |

## 主權模型 API（`https://models.gputw.ai/v1`，另一把金鑰）

不是 REST API：base URL、金鑰（`gtv_live_…` / `gtv_test_…`，控制台 → API 與模型 → 主權模型）與錯誤格式（`{"error": {"code", "message", "retry_after"?}}`）都不同。詳見 [13](../guides/13-model-api.md)。

| 方法 | 路徑 | 說明 | 來源 |
|---|---|---|---|
| GET | `/v1/models` | 可用模型 | site |
| POST | `/v1/chat/completions` | 對話（OpenAI 相容；`gemma-4-26b-a4b`, `medgemma-1.5-4b`；可串流） | site |
| POST | `/v1/videos/generations` | MiniMax H3 影片任務 → `vid_…` | site |
| GET | `/v1/videos/{id}` | 任務狀態 | site |
| GET | `/v1/videos/{id}/content` , `/v1/videos/{id}/last_frame` | 下載 MP4 / 最後一幀 PNG（保留 24 小時） | site |
| POST | `/v1/videos/{id}/cancel` | 取消排隊中的任務（不計費） | site |
| GET | `/v1/webhook_secret` | `callback_url` 簽章用的密鑰 | site |
| POST | `/v1/audio/transcriptions` | 語音辨識（`breeze-asr-25`，multipart） | site |
| POST | `/v1/audio/speech` | 語音合成（`breezyvoice`） | site |

## 🔒 僅限瀏覽器登入（API 金鑰永遠 403）

| 路徑 | 原因 |
|---|---|
| `/auth/ssh-keys`（所有方法） | 新增金鑰等於取得帳號下執行個體的 root SSH，超出任何 scope 能授權的範圍 → 請在控制台 → SSH 金鑰操作（可設定可登入的執行個體與有效期限） |
| `/auth/change-password`, `/auth/change-email/*`, `/auth/delete-account` | 帳號安全與刪除 |
| `POST /orgs/me`, `DELETE /orgs/me` | 建立 / 刪除團隊，不可逆 |
| `POST /payments/checkout` | 儲值需互動式付款跳轉 |
| `/instances/{id}/alerts`, `/instances/alerts/{ruleId}`, `/instances/alert-metrics` | 執行個體指標警示目前僅限控制台設定 |
| `POST /vault/download-token` | 瀏覽器 `<a href>` 下載專用；腳本直接用 `GET /vault/download` + header 即可 |
| `/admin/*` | 管理端，使用者金鑰一律拒絕 |

## 已退役

| 路徑 | 狀態 |
|---|---|
| `GET /config/pricing` | `410` — 改用 `GET /gpus/active` 的每型號費率 |
