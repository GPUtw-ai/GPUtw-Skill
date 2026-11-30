# 14 · GPUtw 海外機房

> SNAPSHOT 2026-12 ｜ 來源：https://gputw.ai/zh-TW/docs/foreign-dc 、公開 Instance API 文件 ｜ 生成程式碼前請 web_fetch 來源頁面確認最新規格

用同一個帳號、同一把 API 金鑰、同樣以新台幣計費，在**歐洲、美洲、亞洲（不含中國）、大洋洲**機房租 GPU。建立之後的所有操作（狀態、exec、連接埠、停止、重啟、刪除、改名、自動停止、指標）都用一般的執行個體 API。

## 下單流程

```
GET /gpus/foreign（公開）──選 catalogId + region──▶ GET /gpus/foreign/quote（公開）──▶ POST /instances/create（instances:create）
```

```bash
# 1. 方案與庫存
curl -fsS -A my-automation/1.0 https://api.gputw.ai/api/gpus/foreign
# 2. 報價（NT$/小時）
curl -fsS -A my-automation/1.0 "https://api.gputw.ai/api/gpus/foreign/quote?catalogId=<id>&gpuCount=1&volumeGb=50"
# 3. 建立
curl -fsS -X POST https://api.gputw.ai/api/instances/create -A my-automation/1.0 \
  -H "Authorization: Bearer $GPUTW_API_KEY" -H "Content-Type: application/json" \
  -d '{"catalogId":"<id>","region":"EUROPE","gpuCount":1,"volumeGb":50,"template":"pytorch","autoStopHours":4}'
```

- `GET /gpus/foreign` → `{ enabled, offers[], storage, templates[] }`。每個 offer 有 `catalogId`, `name`, `vramGb`, `maxCount`, `gpuNtdHr`（每 GPU 每小時 NT$）與 `regions[]`（`region`、`label`、`availability`：`HIGH` / `MEDIUM` / `LOW` / `NONE`）；`templates[]` 列出可啟動的範本（含 `minVramGb` 與首次啟動預估時間）。
- 報價回傳 `gpuNtdHr`, `volumeNtdHr`, `containerDiskNtdHr`, `runningNtdHr`（執行中的總時費）。

### 建立欄位

| 欄位 | 規則 |
|---|---|
| `catalogId` | 來自 `/gpus/foreign`（取代 `nodeId`） |
| `region` | `EUROPE`、`NORTH_AMERICA`、`ASIA` 或 `OCEANIA`；該區須有庫存 |
| `gpuCount` | 1–8，不超過方案的 `maxCount` |
| `volumeGb` | `/workspace` 容量 10–4096 GB（預設 50） |
| `template` | `templates[].id`，例如 `pytorch`、`ubuntu`、`comfyui`、`vllm`；部分需要較大 VRAM |
| `name` / `ports` / `env` / `autoStopHours` ｜ `autoStopAt` | 選填，與台灣機房相同（`env` 最多 32 筆） |

- `201` → 執行個體（`DEPLOYING`）。輪詢到 `RUNNING`；第一次冷啟動會花幾分鐘下載映像。
- `409` → 該區目前沒有庫存，**不會計費**；換區或稍後再試。
- `402` → 付費餘額不足（見下方計費）。`POST /instances/foreign` 是同一個端點的別名。
- 重啟：`POST /instances/{id}/restart` `{"mode":"same"}` 在同區配置新機器；`{"mode":"alternative","region":"ASIA"}` 改到其他區。
- `PUT /instances/{id}` `{"template":"vllm"}` 換範本（停止再啟動，`/workspace` 重置）。

## 與台灣機房的差異

| | 台灣機房 | 海外機房 |
|---|---|---|
| 計費起點 | `RUNNING` | **機器分配起**（含下載映像）；啟動失敗時該次準備時間自動退回 |
| 停止 | 運算停止計費 | 釋放 GPU 並**刪除 `/workspace`**；再啟動是同區的新機器、`/workspace` 為空 |
| `/vault` | 掛載 | 在 SSH 與網頁終端機中以一般資料夾呈現（遠端提供，第一次讀取較慢；反覆讀的大模型先複製到 `/workspace`）。`scp` / `sftp` / exec API 看到的是機器本身 |
| 原始連接埠 | TCP / UDP | 只有 TCP |
| 私人網路 | 支援 | 不支援 |
| 自訂頻寬、`/dev/shm` | 可設定 | 不提供 |
| 試用 / 學研額度 | 可用 | **不可用**：需先完成至少一次儲值，只用付費餘額，啟動時需有至少兩小時費用的可用餘額（`402 FOREIGN_REQUIRES_TOPUP`） |

## 專屬機房與社群機房

每個 GPU 型號可能有兩種機器：**專屬機房**（資料中心等級，穩定）與**社群機房**（第三方主機，價格較低，穩定性與效能可能變動，適合開發與實驗；卡片標示穩定度）。社群機房由第三方維運，對方對機器有實體與系統層級的存取權——**處理敏感資料請用專屬機房或台灣機房**。專屬機房卡片上的認證屬於機房本身，不是 GPUtw 的認證。

## 範本小提示

- **ComfyUI**：`/vault/models` 內的模型會在連線後自動複製到 `/workspace/models`，之後定期同步新檔案；在 ComfyUI 重新整理模型清單即可。
- **vLLM 範本**：下單時填模型（Hugging Face ID 或 `/vault/models/...` 路徑），啟動後在 8000 埠提供 OpenAI 相容 API；受限模型填 HF Token。大型模型建議直接填 Hugging Face ID，讓機器自己下載（比經 `/vault` 傳輸快）。
- 自訂映像：在控制台第 4 步選擇；需求見官方頁面（linux/amd64、以 root 啟動、壓縮後 ≤ 40 GB 等）。

> 🤖 **給 AI**：替使用者開海外機器時，先用報價說明每小時費用，並提醒「計費從機器分配開始」與「停止會刪除 `/workspace`」；建議帶 `autoStopHours`。

## 相關文件

- 官方：https://gputw.ai/zh-TW/docs/foreign-dc
- [02 · 目錄與容量](./02-catalog-and-capacity.md) ｜ [03 · 生命週期](./03-instances-lifecycle.md) ｜ [09 · 帳務](./09-account-billing-teams.md)
