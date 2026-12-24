# Changelog

## V1.0.0 — 2026-09-15

首次發布。

- `SKILL.md`：決策樹（部署 / 監控與除錯 / Vault / 帳號 / 錯誤碼）、15 條 AI 注意事項、12 項常犯錯誤自檢、快速參考
- `guides/00`–`11`：快速開始、認證與 scope、目錄與容量、執行個體生命週期、即時狀態、連接埠、Vault 基礎、分段續傳上傳、伺服器端模型下載、帳務與團隊、錯誤與除錯、端到端流程
- `guides/lang-standards/`：python、nodejs、shell
- `references/endpoints.md`（端點總表）、`references/docs-site.md`（官方文件 19 頁 URL）
- `scripts/gputw_client.py`（stdlib 客戶端）與 4 支範例腳本
- `AGENTS.md`（Codex CLI）、`GEMINI.md`（Gemini CLI）、`SETUP.md`、`commands/`（4 個斜線指令）
- CI：frontmatter、連結、版本同步、AGENTS↔GEMINI 一致性、公開內容守門、官方 URL 存活檢查

## V1.1.0-beta.1 — 2026-09-16

新增官方 **MCP 伺服器**（`mcp/`，npm `@gputw/mcp-server`，TypeScript、MCP SDK 1.30）。

- 18 個工具：目錄（4）、執行個體生命週期（4）、即時狀態（4）、Vault（5），外加預設關閉的 `exec-in-instance`
- `readOnlyHint` / `destructiveHint` / `idempotentHint` 標註，客戶端才能正確分辨讀取與刪除
- 錯誤翻譯：缺哪個 scope、402 要儲值、409 要重選機器、非信封回應代表請求沒到 API
- 回應欄位投影：目錄一筆原始紀錄約 50 欄，投影後 < 20 欄，避免吃掉模型上下文
- `upload-to-vault` 實作完整分段續傳協定（傳輸主機探測、伺服器決定的 chunkSize、`receivedParts` 續傳、sha256 驗證）
- 金鑰只從環境變數讀，不落地、不記錄；輸出中的 `gputw_live_…` 一律遮蔽
- 可作為 Claude Code 外掛安裝（`/plugin marketplace add GPUtw-ai/GPUtw-Skill`），API 金鑰經 `userConfig` 存在安全儲存區
- 55 個離線單元測試（不需網路與金鑰）
- 新增 [`guides/12-mcp.md`](./guides/12-mcp.md)；SKILL.md / AGENTS.md / GEMINI.md 加入 MCP 路由決策

## V1.1.0 — 2026-10-17

穩定版。MCP 伺服器（`@gputw/mcp-server` 1.1.0）結束 beta；並依 [#1](https://github.com/GPUtw-ai/GPUtw-Skill/issues/1) 釐清自訂映像整合的 API 契約。

- **建立復原**：`POST /instances/create` 沒有冪等鍵，也沒有 label / metadata；`GET /instances` 不回傳 `customImage.env` / `args`。新增以 `nodeId` + `template` + `isByoImage` + `createdAt` 對帳的流程（`guides/03` §建立復原）
- **列表**：`GET /instances` 完整、不分頁、無篩選，新→舊，含 `DEPLOYING` / `FAILED`，不含 `TERMINATED`
- **自訂映像就緒**：TCP 連線檢查 `webUiPort`（無 Web UI 時為 `22`），沒有 HTTP path / 狀態碼 / 認證；約 15 分鐘就緒時窗從容器開始執行算起，拉取另有較長時窗
- **`deployPhase`**：補上 `PREPARING`、`CONFIG_ERROR`、`START_FAILED`、`CRASH_LOOP`；`PULLING_IMAGE` 只代表拉取出錯重試中；只在 `DEPLOYING` 時出現。`failureReason` 補上 `FAILED_SCHEDULING`
- **工作區磁碟**：`diskSizeGb` / `rentableStorageGb` 是 GiB；由機器決定、無法在 `create` 指定；限制涵蓋 `/workspace` 與容器其他可寫路徑，不含映像唯讀層；`/resources` 沒有磁碟用量欄位，非 `RUNNING` 時 `usage` 全為 `null`
- **Vault**：`GET /vault/stats` 欄位表（GiB、計費一律新台幣：單價看 `priceNtdPerGbHour`，`vaultStorageRateHr` 是舊式 USD 表示、`usedGb` 是快取值、非即時）；配額檢查用即時用量，上傳與伺服器端下載的進行中保留量互不計入
- **容量衝突**：機器依 GPU 數共用；`409` 訊息更新為 `This machine has no free GPUs right now…` / `Not enough free GPUs on this machine…`；新增 `403 Instance limit reached…`
- **`/workspace` 生命週期**：停止、刪除、重啟、重新設定與 `pod/restart` 都會清空 `/workspace`，只有 `/vault` 保留（先前誤寫為停止會保留）；MCP `stop-instance` 改標 destructive
- **所有權**：他人或不存在的 `/instances/{id}` 一律 `404`
- `create` 的 `201` 回應只含基本欄位；`node`、`exposures`、Web UI 欄位改用 `GET /instances/{id}`

## V1.1.1 — 2026-10-17

更新說明與 npm 發佈。

- 新增「更新」說明：外掛、手動 Skill、只裝 MCP、Codex / Gemini / Cursor / Copilot（`git pull` / submodule / tag）、Claude.ai 重新上傳；README、SETUP、`mcp/README.md`、`guides/12`
- `@gputw/mcp-server` 1.1.0 發佈到 npm；只裝 MCP 可用 `git clone` + `node mcp/dist/stdio.mjs`，或 `npx -y @gputw/mcp-server@latest`
- 版本固定範例改為 `v1.1.1`
- Skill 與 MCP 伺服器版本可以不同：本版 Skill 為 1.1.1，MCP 伺服器仍是 1.1.0（程式未變）

## V1.2.0 — 2026-11-12

補上 V1.1.1 之後上線的公開 API 功能。MCP 伺服器程式未變（仍為 1.1.0）。

- **高速 Vault 機器**：`GET /nodes/available` 每台多了 `fastVault`（`true` = 讀寫 `/vault` 較快，控制台標示「+ 高速永久儲存庫」）；`guides/02` 新增選機器的建議順序
- **自動停止計時器**：`POST /instances/create` 可帶 `autoStopHours` ｜ `autoStopAt`；新增 `PATCH /instances/{id}/auto-stop`（設定 / 延長 / 取消，`instances:manage`）；10 分鐘–30 天；時間到 = 停止
- **容器內關機**：`gputw-shutdown` 與 `POST /instances/self-stop`（`GPUTW_CONTROL_TOKEN`，不需 API 金鑰，`stop` ｜ `terminate`，`202`）
- **批次刪除**：`POST /instances/delete-stopped`（`STOPPED` / `FAILED`，一次 ≤ 100 台，回 `deleted[]` / `skipped[]`）
- **維護中**：執行個體物件新增 `maintenanceSince`；維修期間不計費、資料保留，生命週期操作回 `409 This instance is under maintenance…`
- **工作區磁碟用量**：執行個體物件新增 `diskUsedGb`, `diskLimitGb`, `diskUsageAt`（定期快照，可能為 `null`）
- **連結式 DGX 群組**：目錄新增 `linkGroupSize`；`GET /nodes/link-offers`、`POST /instances/linked`、`GET /instances/linked/{rentalId}`；群組內的環境變數 `GPUTW_LINK_*` / `MASTER_ADDR` / `MASTER_PORT`
- **Vault**：`/vault/stats` 新增級距價 `tier2ThresholdGb`, `tier2PriceNtdPerGbMonth`, `tier2PriceNtdPerGbHour` 與目前費用 `storageNtdPerMonth`, `storageNtdPerHour`；根目錄 `/vault/list` 新增 `stagingBytes`；餘額 ≤ NT$0 的保留期由 30 天改為 **10 天**，之後永久刪除
- **分段上傳**：對同一路徑以相同 `size` + `chunkSize` + `sha256` 重送 `POST /vault/uploads` 會取回原 session（`resumed: true`, `receivedParts[]`），同路徑其他未完成 session 會被中止
- **執行個體名稱**：`create` 可帶 `name`（≤ 40 字；省略 = 下一個空的 `GPU N`），新增 `PATCH /instances/{id}/name`（`instances:manage`，`""` 重設）；每個執行個體物件都有 `name`
- **原地換成自訂映像**：`PUT /instances/{id}` 接受 `customImage`，在同一台機器重新部署、不經過 `STOPPED`、GPU 保留；另需 `instances:create`
- **時間序列指標**：收錄 `GET /instances/{id}/metrics?range=1h|6h|24h`
- **伺服器端下載自動續傳**：中途斷線自動重試 5 次、服務重啟後自動接續；重試期間同一個 `id` 會短暫顯示 `failed`（`error` 含 `retrying automatically` / `resuming`），`guides/08` 的輪詢範例已處理
- `SKILL.md` 快速參考的速率限制更新為與 `guides/10` 一致的現行額度

## V1.3.0 — 2026-11-12

MCP 伺服器 **1.2.0**（`@gputw/mcp-server`）：跟上 1.2.0 文件收錄的 API。

- 新工具（共 22 個，另加預設關閉的 `exec-in-instance`）：`set-instance-auto-stop`、`rename-instance`、`get-instance-metrics`、`delete-stopped-instances`（destructive）
- `create-instance` 可帶 `name`、`autoStopHours` ｜ `autoStopAt`；沒設計時器時回覆會建議設定
- 回應投影新增欄位：機器 `fastVault`、目錄 `linkGroupSize`、執行個體 `name`, `autoStopAt`, `maintenanceSince`, `diskUsedGb`, `diskLimitGb`, `diskUsageAt`
- `list-available-nodes` 說明：從 `/vault` 讀大量資料的工作優先挑 `fastVault: true`
- `download-model-to-vault`：伺服器自動重試期間的短暫 `failed`（`error` 含 retrying / resuming）會繼續等，不再當成失敗
- 68 個離線測試（新增 8 個）
- 公開內容守門腳本改為以雜湊比對（`scripts/validate/denylist.sha256`），腳本本身不再列出內部名稱

## V1.4.0 — 2026-12-01

跟上 V1.3.0 之後上線的公開功能；Skill 與 MCP 伺服器自本版起使用同一個版號（`@gputw/mcp-server` 1.4.0）。文件預設語言改為繁體中文，英文版另存 `*.en.md`。

**語言與文件**
- `README.md` 改為全繁體中文、單一結構；英文版移到 `README.en.md`，兩份頂端都有語言切換
- 新增 `SKILL.en.md`（英文對照，Skill 載入器仍只讀 `SKILL.md`）與 `SETUP.en.md`；`mcp/README.md` 改為繁體中文，英文版 `mcp/README.en.md`
- `SETUP.md` 收錄 Claude Code 手動安裝、斜線指令與 Claude.ai 上傳
- 外掛清單（`.claude-plugin/`、`.agents/plugins/`、`gemini-extension.json`）的說明改為繁體中文，版號統一為 1.4.0
- CI 版本同步檢查涵蓋 `README.en.md`、`SKILL.en.md`、外掛清單、`mcp/package.json` 與 MCP 伺服器的 `VERSION`

**新指南**
- `guides/13-model-api.md`：主權模型 API（`https://models.gputw.ai/v1`，OpenAI 相容）——Gemma 4、MedGemma 對話（圖片輸入、工具呼叫、串流）、MiniMax H3 影片（非同步、`callback_url` 簽章、最後一幀、取消）、Breeze ASR 25 語音辨識、BreezyVoice 語音合成；`gtv_live_` / `gtv_test_` 金鑰、錯誤代碼與帳號限制。價格一律指向官方頁面
- `guides/14-overseas-dc.md`：GPUtw 海外機房——`GET /gpus/foreign`、`/gpus/foreign/quote`、以 `catalogId` + `region` 建立；從機器分配起計費、停止會刪除 `/workspace`、需付費餘額；專屬機房與社群機房

**執行個體**
- `428 VAULT_SYNC_PENDING`（`details.etaMinutes`）與 `vaultSyncAck`：最新的 `/vault` 檔案還在同步時，什麼都不會建立、不收費；`503 VAULT_SITE_UNAVAILABLE`
- `POST /instances/{id}/pod/restart` 現在**預設保留 `/workspace`**（`keepWorkspace: false` 才清空）；先前寫的「會清空」已更正
- 控制台換映像可勾「保留 /workspace」；`/dev/shm` 即時調整、自動擴充與自動縮回；`/resources` 新增 `allocated.shmBaseGb`
- `/resources` 記憶體語意：`ramBytes`（含檔案快取）、`ramProgramBytes`（只算程式，判斷 OOM 用）、DGX Spark 的 `unifiedMemory`
- `deployPhase` 補上 `PREPARING_IMAGE`
- 新增「只在控制台的功能」：私人網路（自己的執行個體互連，僅台灣機房）、Vault 資料夾同步、SSH 金鑰可限定執行個體與有效期限

**Vault 與帳務**
- 兩台機器同時改同一檔：保留兩個版本（`name (conflict …).ext`）；備份狀態；團隊儲存庫 `/team-vault/<名稱>`
- 餘額 ≤ NT$0：保留期間仍計費（餘額變負數），從未付款的帳號只保留 1 天
- 分段上傳 session 連續 6 小時沒收到 part 會自動取消（原寫 48 小時）
- 額度種類：「限台灣 GPU」「限指定 GPU」、新用戶 / 問卷 / 學研試用額度、學研 85 折、海外機房需先儲值（`402 FOREIGN_REQUIRES_TOPUP`）
- 維護中不計費；服務狀態頁 https://gputw.ai/zh-TW/status

**MCP 伺服器 1.4.0**
- 新工具（預設共 26 個）：`restart-container`（`pod/restart`，預設保留 `/workspace`）、`switch-instance-image`（`PUT /instances/{id}`，destructive）、`list-overseas-gpus`、`get-overseas-quote`
- 設定 `GPUTW_MODEL_KEY` 後再註冊 7 個主權模型工具：`list-models`、`create-video`、`get-video`、`download-video`、`cancel-video`、`transcribe-audio`、`synthesize-speech`（外掛安裝時可選填模型金鑰）
- `create-instance`：`nodeId` 改為選填，海外機房用 `catalogId` + `region`（+ `gpuCount`, `volumeGb`, `env`）；新增 `vaultSyncAck`
- `restart-instance`：新增 `vaultSyncAck` 與海外機房換區用的 `region`
- 錯誤翻譯改以 API 回傳的 `code` 判斷：`VAULT_SYNC_PENDING`（附預估分鐘數）、`VAULT_SITE_UNAVAILABLE`、`INSTANCE_IN_MAINTENANCE`、`FOREIGN_REQUIRES_TOPUP`；主權模型 API 的錯誤代碼另有對應提示
- `get-instance-resources` 說明補上記憶體與 `/dev/shm` 欄位語意
- 遮蔽範圍加上 `gtv_live_…` / `gtv_test_…`
- 80 個離線測試（新增 11 個）

## 未發布 — 2026-12-11

**Windows 啟動器**（`windows/`），社群貢獻者 CXPh03n1x（FHSH）開發，連同完整提交紀錄收錄自 [CXPhoenix/gputw-mcp-windows](https://github.com/CXPhoenix/gputw-mcp-windows)（MIT）。
- 免安裝 Rust 啟動器，內含官方 MCP 伺服器與 Node.js；通知區域圖示、API 金鑰管理（Windows 認證管理員）、Skill 安裝、上游版本提醒
- 說明文件改為「已納入官方 Skill」，問題與資安回報改到本儲存庫
- CI：連結檢查略過 `windows/site/`（VitePress 無副檔名連結，由其文件工作流程自行檢查）

## V1.4.1 — 2026-12-24

**資安修正（MCP 伺服器 1.4.1）**：工具參數中的 id 會被放進 API 路徑卻沒有檢查或編碼（CWE-22，用戶端路徑穿越）。`fetch` 會解析 `../`，`?` / `#` 會截掉後面的路徑，所以像 `{"instanceId":"../other-route?x="}` 這樣的值會讓工具帶著使用者的 API 金鑰呼叫別的端點並回傳結果；在提示注入下，標為唯讀的工具可以讀到其他 GET 端點，POST / PATCH / PUT 工具可以打到非預期的端點，繞過客戶端依工具設定的允許清單。此問題由社群回報，並已公開。所有 1.4.0 以前的版本都受影響，請更新。

- 受影響工具：`get-instance-status`、`get-instance-resources`、`get-instance-logs`、`get-instance-events`、`get-instance-metrics`、`restart-instance`、`set-instance-auto-stop`、`rename-instance`、`restart-container`、`switch-instance-image`、`exec-in-instance`，以及主權模型工具 `get-video`、`download-video`、`cancel-video`（原本只做 `encodeURIComponent`，擋不住 `..`）
- 輸入格式：`instanceId`（含 `stop-instance`、`delete-instance`、`delete-stopped-instances` 的 `instanceIds`）必須是 UUID；影片 id 必須是 `vid_` 加英數字。格式不符時工具直接回錯，**不送出任何請求**
- 路徑組裝：新增 `mcp/src/paths.ts`，所有路徑都經 `apiPath()` 逐段 `encodeURIComponent`，並拒絕空段、`.`、`..`；兩個 HTTP 客戶端送出前再檢查一次（含 `%2e` 寫法）
- 查詢字串一律用 `URLSearchParams` 組（`list-vault`、`list-available-nodes`、`get-instance-logs` / `events` / `metrics`、`get-overseas-quote`）
- 新增 `mcp/tests/paths.test.ts`（`../x?`、`..`、`.`、`a/b`、`a#b`、`a?b`、`%2e%2e/x`、空字串、超長字串等，並確認格式不符時沒有任何網路請求）


## V1.4.2 — 2026-12-25

**`delete-stopped-instances` 必須明確指定範圍，與 API 一致**：GPUtw API 的 `POST /instances/delete-stopped` 現在只接受非空的 `instanceIds`（UUID，最多 100 個）或 `{ "all": true }`，空的 `{}` 會回 `400`，避免一次誤刪全部已停止的機器。

- MCP 工具 `delete-stopped-instances` 新增 `all` 參數：`all: true` 刪除所有 `STOPPED` / `FAILED`（一次最多 100 台，由舊到新），送出 `{ "all": true }`；給 `instanceIds` 時只送那些 id
- `instanceIds` 與 `all` 都沒給（或 `all: false`）時工具直接回錯「give instanceIds or set all: true」，**不送出任何請求**；兩者同時給也回錯；`instanceIds` 不可為空陣列
- 1.4.1 以前的版本不帶參數呼叫此工具會送出 `{}`，在新版 API 上會得到 `400`，請更新
- 文件：`guides/03`、`references/endpoints.md`、`SKILL.md` 快速參考改為 `{ "all": true }` / `instanceIds` 二擇一
