# 06 · Vault 儲存空間：概念、瀏覽、單檔上傳、下載

> SNAPSHOT 2026-12 ｜ 來源：https://gputw.ai/en/docs/vault 、公開 Vault API 文件 ｜ 生成程式碼前請 web_fetch 來源頁面確認最新規格

Vault 是每個帳號的持久化網路儲存，掛載在每台執行中執行個體的 **`/vault`**。它獨立於 GPU 機器：執行個體重啟、換機、刪除都不影響；帳號下所有執行個體共享同一個 Vault。

| | `/vault` | `/workspace` |
|---|---|---|
| 生命週期 | 持久、跨執行個體 | 跟著執行個體；刪除即消失 |
| 放什麼 | 資料集、checkpoint、模型權重、輸出——「丟了要重載或重訓的東西」 | 環境建置、解壓、每個 epoch 都讀的資料（本機磁碟較快，先從 `/vault` 複製過來） |
| 費用 | 依大小以新台幣計費、超過門檻的部分較便宜（`GET /vault/stats` 的 `storageNtdPerMonth` 是目前的月費） | 含在執行個體內 |
| 餘額 ≤ NT$0 | 保留 **10 天**（從未付款的帳號只保留 **1 天**）後**永久刪除**；保留期間仍計費、餘額會變負數，補足後即可取回；每封通知都寫明確切的刪除日期 | — |

路徑一律**相對於 Vault 根目錄**（`models/foo.safetensors`，不是 `/vault/models/foo.safetensors`）。

## 四種把檔案放進 Vault 的方法

| 方法 | 何時用 | 需要 | 指南 |
|---|---|---|---|
| 單請求上傳 `POST /vault/upload` | 小檔（經主站 ≤ ~90 MB；經傳輸主機無上限） | `vault:write` | 本章 |
| 分段續傳 `POST /vault/uploads` … | > 90 MB、不穩定網路、要續傳；單檔最大 2 TB | `vault:write` | [07](./07-vault-chunked-upload.md) |
| 伺服器端下載 `POST /vault/downloads` | 檔案在網址或 Hugging Face 上，不想經過本機 | `vault:write` | [08](./08-vault-model-download.md) |
| SCP / rsync 到 `ssh.gputw.ai:2222` | 已有執行中的執行個體與 SSH 金鑰 | 控制台加 SSH 金鑰 | [03](./03-instances-lifecycle.md) |

## 兩個主機名

| 主機 | 服務範圍 | 何時用 |
|---|---|---|
| `https://api.gputw.ai/api` | 全部 API | 列表、狀態、刪除、伺服器端下載、其他所有東西 |
| `https://upload.gputw.ai/api` | **只有**傳輸路由：`/vault/upload`, `/vault/uploads/*`, `/vault/download`, `/vault/download-zip` | 大檔上傳 / 下載——沒有 100 MB 請求上限、沒有 ~100 秒逾時、速度快很多 |

傳輸主機上其他路徑一律 `404`（包含 `/vault/list`, `/vault/stats`, `/vault/downloads`）。認證、配額與欠費檢查完全相同。用之前先探測：

```bash
TRANSFER="https://upload.gputw.ai"
curl -fsS --max-time 5 "$TRANSFER/health" >/dev/null 2>&1 || TRANSFER="https://api.gputw.ai"
```

## 瀏覽：`GET /vault/list?path=models`（`vault:read`）

```json
{ "path": "models", "totalBytes": 123456789,
  "files": [ { "name": "sd_xl_base.safetensors", "size": 6938078334, "modifiedAt": "…", "type": "file" },
             { "name": "loras", "size": null, "modifiedAt": "…", "type": "directory" } ] }
```

`404 Folder not found` = 路徑不存在。

列根目錄（不帶 `path`）時另有 `stagingBytes`：還沒完成的分段上傳與伺服器端下載暫存的位元組。它們不會出現在 `files` 裡，但**計入用量與計費**；數字一直很大代表有放棄的上傳 session，用 `DELETE /vault/uploads/{uploadId}` 中止（見 [07](./07-vault-chunked-upload.md)），或等連續 6 小時沒收到 part 後自動取消。

## 用量與配額：`GET /vault/stats`（`vault:read`，只在 `api.gputw.ai`）

| 欄位 | 型別 / 單位 | 意義 |
|---|---|---|
| `vaultSizeGb` | number，GiB | 計費用的 Vault 大小，是**快取值**（上傳、刪除時與定期更新），不是即時值 |
| `usedGb` | number，GiB | 舊名，與 `vaultSizeGb` 相同（同樣是快取） |
| `billedGb` | number，GiB | 同上 |
| `quotaGb` | number，GiB | 帳號配額（2³⁰ bytes × `quotaGb`） |
| `priceNtdPerGbHour` / `priceNtdPerGbMonth` | number，**NT$ / GiB** / 小時（月 = 720 小時） | 基本單價（門檻以內） |
| `tier2ThresholdGb` | number，GiB | 級距門檻：超過這個大小的**那一部分**改用 `tier2*` 單價 |
| `tier2PriceNtdPerGbMonth` / `tier2PriceNtdPerGbHour` | number，NT$ / GiB | 超過門檻部分的單價（較便宜） |
| `storageNtdPerMonth` / `storageNtdPerHour` | number，NT$ | **目前的儲存費**（已套用級距；免費保存中的復原資料不計）。估總費用用這兩個，不要自己拿 `vaultSizeGb × 單價` 乘 |
| `vaultStorageRateHr` | number，USD / GiB / 小時 | 同一單價的舊式 USD 表示，**不是**總費用，也**不是**新台幣。實際扣款一律以新台幣計 |
| `transfersBlocked` | boolean | `true` 時上傳 / 下載被擋（通常是欠費） |

另有配額申請相關欄位（`pendingRequest`、`maxRequestGb`、`autoApproveMaxGb`）與 `balanceNtd`；配額申請請引導控制台。

**可用空間檢查用的是即時用量，不是 `usedGb`。** 不要用 `quotaGb - usedGb` 做嚴格判斷，它可能落後實際用量：
- 建立分段上傳 session：即時用量 + 你其他進行中 session 的宣告大小 + 本次 `size` 超過配額 → `413`
- 開始伺服器端下載（`POST /vault/downloads`）：即時用量 + 其他進行中下載 + 本次大小（來源有提供時）超過配額 → `413`
- 兩者**互不計入**：上傳檢查看不到進行中的下載，反之亦然。完成後都會再檢查一次，超額的檔案會被移除。併發上傳與下載時請自行保留餘裕。
- 暫存的分段與下載中的部分檔案都計入即時用量。

## 建資料夾 / 改名 / 刪除（`vault:write`）

| 呼叫 | Body | 回應 |
|---|---|---|
| `POST /vault/mkdir` | `{ "path": "datasets/imagenet" }` | `201` |
| `POST /vault/rename` | `{ "from": "tmp/a.bin", "to": "models/a.bin" }` | `200`；`404 File not found`、`409 Target already exists` |
| `DELETE /vault/delete` | `{ "filename": "tmp/a.bin" }` | `200` |

## 單請求上傳：`POST /vault/upload?path=<folder>`（`vault:write`）

multipart/form-data，欄位名 `file`。經主站請保持 ≤ ~90 MB；經傳輸主機可傳多 GB。

```bash
curl -fsS -X POST "$TRANSFER/api/vault/upload?path=datasets" -A my-automation/1.0 \
  -H "Authorization: Bearer $GPUTW_API_KEY" -F "file=@train.csv"
# → 201 { "name": "train.csv", "size": 1234, "modifiedAt": "…", "type": "file" }
```

`413` = 超過 Vault 配額；`507` = 儲存空間暫時不足（稍後重試或聯絡支援）。

## 下載（`vault:read`）

```bash
# 單檔（支援 Range，可續傳）
curl -fsS -A my-automation/1.0 -H "Authorization: Bearer $GPUTW_API_KEY" \
  "$TRANSFER/api/vault/download?filename=models/model.safetensors" -o model.safetensors

# 整個資料夾打包成 zip 串流（不壓縮）
curl -fsS -A my-automation/1.0 -H "Authorization: Bearer $GPUTW_API_KEY" \
  "$TRANSFER/api/vault/download-zip?folder=datasets" -o datasets.zip
```

腳本直接帶 `Authorization` header 即可；`POST /vault/download-token` 是瀏覽器 `<a href>` 用的，API 金鑰無法呼叫。

## 機器速度：高速儲存庫

每台執行個體看到的都是同一個 `/vault`，但速度不同。部署頁標示「**+高速儲存庫（即時）**」的機器（API 上 `GET /nodes/available` 的 `fastVault: true`）讀寫可達數百 MB/s、檔案變更立即出現；標示「+永久儲存庫」的機器經網路存取同一批檔案，載入大型模型較慢。兩者 GPU 價格相同。每次開機都要從 `/vault` 載入大模型的工作請選 `fastVault: true`（見 [02](./02-catalog-and-capacity.md)）。

## 兩台機器同時改同一個檔案

兩台機器幾乎同時修改 `/vault` 裡的同一個檔案時，**兩個版本都會保留**：較新的留在原檔名，另一個放在旁邊，檔名形如 `name (conflict 2026-11-29 2308).ext`。不會有內容被覆蓋，留下要的那個、刪掉另一個即可；這些副本同樣計入容量。暫存與快取檔（`.part`、`.tmp`、`__pycache__` 等）不另存副本。

> 💡 多台機器處理同一批資料夾時，讓每台把輸出寫到不同檔名（例如加上機器名稱或執行編號）。

## 備份狀態

檔案也會另外複製一份備份。控制台 Vault 頁的「備份」欄位顯示進度；「備份中」時檔案本身已經存好、可以使用，不需要做任何事。以 `.tmp`、`.part` 結尾或以 `~` 開頭的檔案，改成最終檔名後才會備份。

## 團隊儲存庫

每個團隊可以建立團隊儲存庫，成員的機器會在 `/team-vault/<名稱>` 看到它（台灣與海外機房都可用）。可編輯的成員能讀寫，檢視者只能讀取。檔案要放在 `/team-vault/<名稱>/` 裡；`/team-vault` 本身是唯讀的。個人的 `/vault` 仍然只屬於自己。

## Vault 資料夾同步（控制台）

部署時可選「開機時同步 Vault 資料夾」：選定的資料夾在開機後複製到執行個體的本機磁碟，適合需要大量小檔快速讀寫的工作。模式「同步」每次開機都複製、變更可存回 Vault；「只複製一次」不存回。停止或刪除前會先存回（最多約 10 分鐘，這段時間不計費）。此功能在控制台操作，見 [03](./03-instances-lifecycle.md) §只在控制台的功能。

## ComfyUI 的模型擺放

放在 `models/<category>/` 就會出現在 ComfyUI 的選單（重新整理後）：`checkpoints`, `diffusion_models`, `text_encoders`, `vae`, `loras`, `clip_vision`, `controlnet`, `upscale_models`, `embeddings`。

## 相關文件

- [07 · 分段續傳上傳](./07-vault-chunked-upload.md) ｜ [08 · 伺服器端模型下載](./08-vault-model-download.md)
- 官方：https://gputw.ai/zh-TW/docs/vault
