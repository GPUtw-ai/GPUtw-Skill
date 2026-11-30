# 04 · 即時狀態：輪詢、用量、事件、日誌、執行指令

> SNAPSHOT 2026-12 ｜ 來源：公開 Instance runtime API 文件、https://gputw.ai/en/docs/instance-runtime 、/monitoring ｜ 生成程式碼前請 web_fetch 來源頁面確認最新規格

生命週期 API 描述執行個體**被配置成什麼**；本章的端點描述它**現在在做什麼**。全部需要 `instances:read`（除非另註），且只會觸及同帳號的執行個體（不存在或屬於他人一律 `404`）。

## `GET /instances/{id}/status` — 輪詢專用

刻意做得小而便宜：一次容器狀態讀取，不含機器紀錄、連接埠表或遙測。等機器開起來就用它，每 5 秒一次。

```jsonc
{
  "instanceId": "…",
  "status": "DEPLOYING",           // 平台認定的狀態
  "deployPhase": "PREPARING",      // 僅 DEPLOYING 時出現，其他狀態不含此欄位；見下表
  "podPhase": "Pending",           // 容器層回報的狀態
  "ready": false,
  "restartCount": 0,
  "waitingReason": "ContainerCreating",
  "terminatedReason": null,
  "failureReason": null,           // FAILED_SCHEDULING_MEMORY | FAILED_SCHEDULING | IMAGE_PULL_FAILED | CONTAINER_CRASHING | POD_FAILED
  "createdAt": "…", "startedAt": null, "uptimeSec": null
}
```

`status` 與 `podPhase` 不一致的時候，正是出問題的時候——這也是輪詢客戶端想偵測的情況。

| `deployPhase` | 意思 |
|---|---|
| `SCHEDULING` | 等待排程（容器尚未建立時也顯示這個） |
| `PREPARING` | 建立容器：儲存掛載與**正常拉取映像**都在這裡，外部無法區分，大映像會停留數分鐘 |
| `PREPARING_IMAGE` | 映像已在機器上、正在準備（解開）中，大映像會停留一段時間；不是錯誤 |
| `PULLING_IMAGE` | 拉取**出錯後重試中**，不是正常拉取 |
| `STARTING` | 容器已執行，等待就緒（自訂映像的 TCP 檢查見 [03](./03-instances-lifecycle.md) §自訂映像的就緒判定） |
| `RUNNING` | 已就緒 |
| `CONFIG_ERROR` / `START_FAILED` / `CRASH_LOOP` | 設定錯誤 / 無法啟動 / 反覆崩潰 → 讀 `/logs?previous=1` |

`failureReason` 只在 `DEPLOYING` 與 `FAILED` 計算；已 `FAILED` 的執行個體容器通常已移除，所以常為 `null`。持久的失敗說明在 `GET /instances/{id}/startup-log`。

```bash
until [ "$(curl -fsS -A my-automation/1.0 "$API/instances/$ID/status" -H "Authorization: Bearer $KEY" \
          | python3 -c 'import sys,json;print(json.load(sys.stdin)["data"]["status"])')" = RUNNING ]; do
  sleep 5
done
```

輪詢時要處理三種結束：`RUNNING`（成功）、`FAILED`（讀 logs/events）、`INSUFFICIENT_FUNDS`（儲值）。建議設整體逾時（例如 20 分鐘）。

## `GET /instances/{id}/resources` — 配置 + 用量 + 燒錢速度

利用率沒有它的上限就沒意義，所以一次回傳三者：

```jsonc
{
  "instanceId": "…", "status": "RUNNING",
  "allocated": { "gpuCount": 1, "gpuModel": "RTX 4090", "vramGb": 24, "cpuCores": 16, "ramGb": 64,
                 "shmSizeGb": 8,     // /dev/shm 目前實際大小（自動擴充 / 縮回會改變它）
                 "shmBaseGb": 8,     // 使用者自己的 /dev/shm 設定值
                 "diskSizeGb": 500, "bandwidthMbps": 100 },
  "usage": {
    "cpuPct": 62.4,          // 單核百分比，跨核加總
    "ramBytes": 18253611008, // 容器工作集（含它讀過、仍在使用的檔案快取）
    "ramProgramBytes": 9126805504, // 只算程式本身：用量減去頁面快取（共享記憶體算在快取那一部分）
    "ramPct": 26.5,          // ramBytes 對執行個體自己的 ramGb
    "gpuPct": 97, "vramUsedMib": 21430, "vramPct": 87.2,
    "netInMbps": 4.21, "netOutMbps": 0.88, "bandwidthPct": 0.9,
    "sampledAt": "…",
    "source": "prometheus"   // prometheus | fallback | none
  },
  "billing": { "hourlyRate": 0.42, "computeHourlyRate": 0.39, "extraPortFee": 0 }
}
```

> ⚠️ **每個指標都是數字或 `null`，永遠不會用 `0` 代替。** `source` 說明樣本來源：`prometheus`（即時）、`fallback`（次要輪詢器）、`none`（沒有遙測，所有指標皆 `null`）。因此「閒置的 0%」和「沒在回報」是分得開的——**不要把 `null` 當 0，也不要把 `0` 當成沒遙測**。沒有 GPU 遙測的機器 `gpuPct` / `vramUsedMib` 為 `null`，其他指標照常。

百分比皆以執行個體**自身配置**為分母，不是整台主機。

- **只有 `RUNNING` 才查詢遙測。** `DEPLOYING`、`STOPPED`、`FAILED` 等狀態一律回 `source: "none"`、所有指標 `null`；此時的 `sampledAt` 是回應時間，不代表樣本年齡。
- `allocated` 的 `*Gb` 單位是 GiB。
- `/resources` **沒有磁碟用量欄位**：只有 `allocated.diskSizeGb`（上限）。容器內的 `df` 看到整台機器的檔案系統，不能當配額檢查。
- **記憶體怎麼讀**：`ramBytes` 包含程式讀過的檔案快取，讀大量資料後會偏高但不代表快 OOM；判斷 OOM 風險看 `ramProgramBytes`。這個回應裡主機的頁面快取不會被算成「已使用」。
- **統一記憶體（DGX Spark）**：GPU 與 CPU 共用同一塊記憶體、驅動不回報顯示記憶體，此時 `usage.unifiedMemory` 為 `true`，`vramUsedMib` 是**這台執行個體自己的程序**配置的 GPU 記憶體總和（與 `nvidia-smi` 逐程序列出的數字相同），還沒取樣前為 `null`。
- **網路**：`netInMbps` / `netOutMbps` 是目前速率，`bandwidthPct` 以執行個體的 `bandwidthMbps`（網路方案）為分母。

### 工作區磁碟用量（執行個體物件）

`GET /instances/{id}`、`GET /instances` 的每一筆都有：

| 欄位 | 說明 |
|---|---|
| `diskUsedGb` | `/workspace`（與容器其他可寫路徑）目前用量，GiB；**`/vault` 不算** |
| `diskLimitGb` | 這台的上限，GiB |
| `diskUsageAt` | 這筆量測的時間 |

是**定期量測的快照**（`RUNNING` 後約 1 分鐘內有第一筆，之後約每 10 分鐘更新），不是即時值；還沒量到時三個欄位都是 `null`。要即時精確的數字，在容器內自行量測（見 [03](./03-instances-lifecycle.md) §工作區磁碟）。用 `diskUsedGb / diskLimitGb` 接近 1 當作「快滿了，該清或搬到 `/vault`」的警訊。

## `GET /instances/{id}/metrics?range=1h` — 時間序列

`range` = `1h`（約每 15 秒一點）、`6h`（每分鐘）、`24h`（每 5 分鐘），預設 `1h`。回傳點陣列：

```json
[ { "time": "14:05", "cpu": 37.5, "ram": 21474836480, "gpu": 98, "vram": 22100, "netIn": 0.4, "netOut": 0.1 }, … ]
```

`cpu` / `gpu` 是 %、`ram` 是 bytes、`vram` 是 MiB、`netIn` / `netOut` 是 Mbps；多 GPU 時另有 `gpus[{ util, vram }]`（每張卡），`gpu` / `vram` 是平均 / 總和。沒有遙測時是空陣列或 `gpu: null`——**`null` 不是 0**。只要「現在」的數字用 `/resources`；要趨勢（例如「最近一小時 GPU 有沒有在跑」）用這個。

## `GET /instances/active` — 現在跑著什麼

所有 `DEPLOYING` / `RUNNING` 執行個體，各自附上即時 `pod`（`phase`, `ready`, `restartCount`, `startedAt`, `image`, `waitingReason`, `terminatedReason`, `uptimeSec`）與 `usage`。一次呼叫看全帳號。

## `GET /instances/{id}/events?limit=20` 與 `GET /instances/{id}/logs?tail=200&previous=1`

- **events**：結構化事件 `{ type, reason, message, count, lastSeen }`，`limit` 1–100（預設 20）。事件只屬於目前這個容器；重新部署不會繼承上一個的失敗。沒有容器時回 `{ "events": [], "podExists": false }`。
- **logs**：容器日誌尾端。`tail` 上限 2000 行，回應上限 48 KiB（舊行被丟棄並標記 `… (truncated)`）。**`previous=1` 讀上一個容器的日誌**——crash loop 時真正的錯誤只會在那裡。

```bash
curl -fsS -A my-automation/1.0 -H "Authorization: Bearer $KEY" "$API/instances/$ID/logs?tail=100&previous=1"
```

> ℹ️ 事件、日誌與指令輸出在離開伺服器前都會移除基礎設施識別：主機名變成 `worker-node`、內網 IP 變成 `[internal-ip]`。看到這些佔位字串是正常的。

除錯順序（`FAILED` 或 `CrashLoopBackOff`）：`/status` 看 `failureReason` → `/events` 看 `reason` → `/logs?previous=1` 看實際錯誤 → 必要時 `/startup-log`。

## `GET /instances/{id}/runs?limit=50` — 計費區段

此執行個體經歷過的計費區段（新→舊，`limit` 1–200），每筆有 `startedAt`, `endedAt`, `endStatus`, 當時的硬體規格與 `hourlyRate`，以及衍生的 `durationSec`, `active`。帳單就是從這些紀錄算出來的。

## `POST /instances/{id}/exec` — 在容器內執行一個指令（`instances:exec`）

```jsonc
// 請求
{ "command": ["nvidia-smi", "--query-gpu=utilization.gpu", "--format=csv"], "timeoutMs": 30000 }
// 回應
{ "stdout": "…", "stderr": "", "exitCode": 0, "truncated": false }
```

- `command` 是 **argv 陣列**，原封不動交給容器執行——中間**沒有 shell**，不會做分詞或萬用字元展開，也沒有注入面。要用管線或 glob 就明確要 shell：`["sh", "-c", "ls /workspace | wc -l"]`。
- 每個串流輸出上限 256 KiB（超過 `truncated: true`）；`timeoutMs` 預設 30 秒、最大 120 秒，逾時回 `504`。
- 必須 `status: RUNNING`。與其他執行個體動作共用速率限制（每使用者 60 次 / 5 分鐘）。
- 1–64 個參數，每個 ≤ 4096 字元。

> ⚠️ **這是執行個體上的 root shell。** 需要獨立的 `instances:exec` scope，除 `full` 外沒有 preset 包含它；每次呼叫寫入稽核紀錄（指令與結束碼，不含輸出）。不要把它給共用或第三方自動化。

## 從容器內關機：`gputw-shutdown` / `POST /instances/self-stop`

工作跑完就讓機器自己關，不用從外面輪詢、也不需要 API 金鑰。

```bash
python train.py && gputw-shutdown            # 成功才關（停止：紀錄與 /vault 保留）
python train.py ;  gputw-shutdown            # 不論成敗都關
python train.py ;  gputw-shutdown --terminate  # 直接刪除執行個體
```

- `gputw-shutdown` 內建於 GPUtw 的基底映像（範本）。自訂映像若不是 `FROM` GPUtw 基底映像，就直接呼叫 API——容器內一樣有注入的環境變數：

```bash
curl -X POST "$GPUTW_API_URL/api/instances/self-stop" \
  -H "Authorization: Bearer $GPUTW_CONTROL_TOKEN" \
  -H "Content-Type: application/json" -d '{"action":"stop"}'   # 或 "terminate"
```

- `GPUTW_CONTROL_TOKEN` 只代表「這一台」，只能關自己，碰不到帳號的其他東西，所以放在容器裡是安全的。
- 回 `202 Accepted`，關機在回應送出**之後**才發生；對已停止的執行個體送 `stop` 會成功但沒有變化。
- 用注入的 `$GPUTW_API_URL`，不要改成其他位址。
- 關機一樣會清空 `/workspace`：先把成果複製到 `/vault`。
- 搭配 `autoStopHours`（[03](./03-instances-lifecycle.md) §自動停止）：工作正常結束時自己關，卡住時由計時器兜底。

## `POST /instances/{id}/pod/restart` — 原地重建容器（`instances:manage`）

以相同映像與連接埠原地重新建立容器。

- **`/workspace`（含 `/home` 與 `/root`）預設保留**並放回新的容器；送 `{ "keepWorkspace": false }` 則以空白的 `/workspace` 重新開始。
- 保留不了（機器磁碟太滿，或 `/workspace` 超過磁碟上限）→ 呼叫失敗、容器不受影響；確定要清空時才以 `keepWorkspace: false` 重試。
- 安裝在 `/workspace` 以外的東西（apt、系統 Python 的 pip 套件）會恢復成映像原狀。
- 自訂映像不能這樣重啟（其 registry 憑證在停止/失敗時已清除）——改用 `PUT /instances/{id}` 指定範本，或重新部署。

## 在 Notebook 裡看 GPU（來源：Monitoring 頁）

- `!nvidia-smi`（cell）；`nvitop`（在 terminal 分頁跑，不要在 cell，因為它不會結束）；PyTorch `torch.cuda.mem_get_info()` / `torch.cuda.max_memory_allocated()`。
- 「訓練跑著但 GPU 利用率很低」通常是在等資料，不是算力不足。
- W&B：`WANDB_DIR=/vault` 讓 run 歷史活過執行個體；`WANDB_MODE=offline` 之後再 sync。
- Hugging Face：`HF_HOME=/vault/hf`（跨執行個體快取）、`HF_XET_HIGH_PERFORMANCE=1`；**在 import transformers/diffusers 之前**設定（部署時用 `env`）。
- 不要把 `WANDB_API_KEY` / `HF_TOKEN` 貼進 notebook（會留在 `.ipynb`）；部署時用 `customImage.env` 或 SSH 環境變數傳入。

## 相關文件

- [03 · 生命週期](./03-instances-lifecycle.md) ｜ [10 · 錯誤與除錯](./10-errors-and-troubleshooting.md) ｜ [11 · 工作流程](./11-workflows.md)
- 官方：https://gputw.ai/zh-TW/docs/instance-runtime 、https://gputw.ai/zh-TW/docs/monitoring
