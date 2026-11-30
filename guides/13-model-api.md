# 13 · 主權模型 API：對話、影片（MiniMax H3）、語音

> SNAPSHOT 2026-12 ｜ 來源：https://gputw.ai/zh-TW/docs/model-api 、https://gputw.ai/zh-TW/models ｜ 價格與帳號限制以官方頁面與控制台為準，不要自己報數字

不用租執行個體，按用量呼叫在 GPUtw 台灣 GPU 上執行的開放模型。對話與語音端點與 **OpenAI 相容**：任何 OpenAI SDK 或工具，只要改 base URL 與金鑰即可使用。資料不出境；平台不保存提示詞、音訊、文字與輸出，只保留計費所需的用量（token 數、音訊秒數或字數）與時間。

| 項目 | 值 |
|---|---|
| Base URL | `https://models.gputw.ai/v1` |
| 金鑰 | `gtv_live_…`（正式）、`gtv_test_…`（測試）。在控制台 → **API 與模型 → 主權模型** 建立，只顯示一次。**不是** `gputw_live_` 的 REST API 金鑰 |
| 計費 | 從 GPUtw 餘額扣款，約每分鐘結算一次，列在帳務頁的使用紀錄。目前價格見控制台的主權模型頁與 https://gputw.ai/zh-TW/models |
| 餘額用完 | `402 insufficient_balance`；已在執行的請求一定會完成 |

## 模型

| `model` | 用途 | 重點 |
|---|---|---|
| `gemma-4-26b-a4b` | 對話、推理、工具呼叫、圖片輸入 | Google Gemma 4（MoE），256K tokens 上下文（提示與回答共用） |
| `medgemma-1.5-4b` | 醫療文字與影像理解 | 128K tokens 上下文。**僅供研究與開發，不可作為臨床診斷依據** |
| `breeze-asr-25` | 語音辨識 | 專為台灣華語與中英夾雜微調，附時間戳記，可輸出 SRT / VTT |
| `breezyvoice` | 語音合成 | 台灣華語，預設聲音；數字、日期、金額照台灣習慣念 |
| `minimax-h3` | 影片生成（含聲音） | 文字或圖片生成影片，480p / 720p / 768p / 1080p / 2K，1–15 秒 |

```bash
export GPUTW_MODEL_KEY=gtv_live_...
curl https://models.gputw.ai/v1/models -H "Authorization: Bearer $GPUTW_MODEL_KEY"
```

## 對話（`POST /v1/chat/completions`）

```python
from openai import OpenAI
import os
client = OpenAI(base_url="https://models.gputw.ai/v1", api_key=os.environ["GPUTW_MODEL_KEY"])
reply = client.chat.completions.create(
    model="gemma-4-26b-a4b",
    messages=[{"role": "user", "content": "用三句話介紹台灣"}],
)
print(reply.choices[0].message.content)
```

- 支援欄位：`messages`, `max_tokens` / `max_completion_tokens`, `temperature`, `top_p`, `top_k`, `min_p`, `presence_penalty`, `frequency_penalty`, `repetition_penalty`, `stop`, `seed`, `n`（1–4）, `response_format`, `tools`, `tool_choice`, `logprobs`, `chat_template_kwargs`；其他欄位會被忽略。
- 沒給 `max_tokens` 時，回答可以一直延續到上下文用完，不會被預設上限截斷——需要控制成本就自己設。
- **串流**：`"stream": true` 以 OpenAI 格式的 SSE 回傳；最後一個 chunk 帶 `usage`，計費以此為準。中途斷線只付已產生的 token。
- **圖片輸入**：兩個對話模型都能看圖。只接受 `data:` URL 內嵌（PNG、JPEG、WebP，每次最多 4 張）；`https://` 圖片連結會被拒絕。
- **工具呼叫與 JSON**：Gemma 4 支援 OpenAI 格式的 `tools`（含強制 `tool_choice`）與 `response_format: {"type": "json_object"}`。要簡短回答可傳 `"chat_template_kwargs": {"enable_thinking": false}` 關閉逐步思考。

## 影片生成（MiniMax H3）

非同步：送出 → 輪詢（或用 `callback_url` 讓平台通知）→ 下載 MP4（保留 24 小時）。

```bash
# 1. 送出
curl https://models.gputw.ai/v1/videos/generations \
  -H "Authorization: Bearer $GPUTW_MODEL_KEY" -H "Content-Type: application/json" \
  -d '{"model": "minimax-h3", "prompt": "台灣夜市，緩慢推軌鏡頭", "resolution": "768p", "seconds": 5, "aspect_ratio": "16:9"}'
# 2. 每 5–10 秒輪詢，直到 status 為 completed 或 failed
curl https://models.gputw.ai/v1/videos/vid_... -H "Authorization: Bearer $GPUTW_MODEL_KEY"
# 3. 下載
curl -o out.mp4 https://models.gputw.ai/v1/videos/vid_.../content -H "Authorization: Bearer $GPUTW_MODEL_KEY"
```

| 欄位 | 說明 |
|---|---|
| `resolution` | `480p`, `720p`, `768p`（最長 12 秒）, `1080p`, `2k`（最長 10 秒）；依解析度按每秒影片計費 |
| `seconds` | 1–15 |
| `aspect_ratio` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4` |
| `image_url` | 選填，第一幀（`https://` 或 `data:` URL）；也接受 `last_frame` 與 `reference_images` |
| `reference_roles` | 選填，每張參考圖一個：`character` / `scene` / `prop` |
| `reference_audios` | 選填，只能搭配 `reference_images`：1–3 段參考人聲（WAV、MP3、FLAC、Ogg，每段 ≤ 20 秒、≤ 10 MB），prompt 中以 `<Audio 1>`…`<Audio 3>` 指名 |
| `callback_url` | 選填 `https://`：結束（完成、失敗、取消）時 POST 與 `GET /videos/<id>` 相同的 JSON，附 `x-gputw-signature`（`t=<unix>,v1=<HMAC-SHA256 hex>`，密鑰用 `GET /webhook_secret` 取得，簽 `"<t>.<body>"`）；沒回 2xx 會在約 10 分鐘內重試 5 次 |
| `generate_audio` | 預設 `true` |

- 狀態：`queued`（附 `queue_position`、`estimated_wait_seconds`，只是估計）→ `in_progress`（`progress` 為估計值）→ `completed` ｜ `failed`（看 `error.code`；**失敗不計費**，被取消的任務也是 `failed`、`error.code` 為 `cancelled`）。
- `GET /videos/<id>/last_frame` 下載最後一幀 PNG，可直接當下一段的 `image_url`。
- 還在排隊的任務用 `POST /videos/<id>/cancel` 取消，不計費。

> 🤖 **給 AI**：影片依秒數與解析度計費；長片或 1080p / 2K 先跟使用者確認，並提醒結果只保留 24 小時。

## 語音辨識（`POST /v1/audio/transcriptions`，Breeze ASR 25）

```bash
curl https://models.gputw.ai/v1/audio/transcriptions \
  -H "Authorization: Bearer $GPUTW_MODEL_KEY" \
  -F file=@meeting.mp3 -F model=breeze-asr-25 -F response_format=srt -o meeting.srt
```

| 欄位 | 說明 |
|---|---|
| `file` | 音訊檔，最大 25 MB、最長 30 分鐘；常見格式皆可（mp3、m4a、wav、webm、ogg、flac、mp4…） |
| `language` | 選填，預設 `zh` |
| `prompt` | 選填，詞彙或情境提示（產品名稱、人名、專有名詞） |
| `temperature` | 選填，0–1 |
| `response_format` | `json`（預設，`{"text": "…"}`）、`text`、`verbose_json`（分段，含起訖秒數）、`srt`、`vtt` |

依音訊秒數計費（無條件進位，每次至少 1 秒）；失敗不計費。句子裡的 instance、checkpoint 這類英文詞會照原樣輸出。

## 語音合成（`POST /v1/audio/speech`，BreezyVoice）

```bash
curl https://models.gputw.ai/v1/audio/speech \
  -H "Authorization: Bearer $GPUTW_MODEL_KEY" -H "Content-Type: application/json" \
  -d '{"model": "breezyvoice", "voice": "tw-female-1", "input": "您好，歡迎使用 GPUtw。", "response_format": "mp3"}' \
  -o hello.mp3
```

- `input` 最多 2,000 字（較長的會依句切分、依序念出）；`response_format`：`mp3`（預設）、`wav`、`opus`、`pcm`（16-bit、24 kHz、單聲道）；`speed` 0.25–4.0。
- 聲音：目前只有預設聲音（`tw-female-1`）。為避免冒充真人，**不提供**以自己的錄音複製聲音。
- 依輸入字數計費（去除前後空白，每次至少 1 字）；失敗不計費。

## 錯誤與限制

錯誤格式是 `{"error": {"code", "message", "retry_after"?}}`（**不是** REST API 的 `success/data/error` 信封）。請依 `code` 判斷：

| 狀態 + `code` | 處理 |
|---|---|
| `401 invalid_api_key` | 金鑰缺少、已撤銷或不存在 |
| `401 key_expired` | 金鑰過了到期日 → 延長或建新的 |
| `402 insufficient_balance` | 儲值 GPUtw 餘額 |
| `403 model_not_allowed` | 這把金鑰只允許其他模型 → 在金鑰頁修改 |
| `429 key_budget_exceeded` | 金鑰達到每月或總額花費上限 → 調高或等下個月（台北時間） |
| `400 model_not_found` / `invalid_request` / `invalid_image` | 修正請求 |
| `429 concurrency_limit` / `rate_limited`（影片：`capacity_exceeded` / `rate_limited`） | 等 `retry_after` 秒，降低並行數 |
| `503 model_not_available` | 模型啟動中或滿載 → `retry_after` 秒後重試 |
| `400 invalid_audio` / `audio_too_long`（> 30 分鐘；測試金鑰 60 秒） | 修正音訊 |
| `413 file_too_large` | 超過 25 MB |
| `400 input_too_long`（> 2,000 字；測試金鑰 200 字） / `invalid_voice` | 修正輸入 |

- **金鑰設定**：每把金鑰可限制允許的模型、每月與總額花費上限、到期日。給第三方或 CI 用的金鑰請設上限與到期日。
- **測試金鑰** `gtv_test_`：語音模型不計費，但語音辨識每次最多 60 秒、語音合成每次最多 200 字。
- **帳號限制**：每個帳號對每個模型各有並行與每分鐘次數上限，由帳號的所有金鑰共用；目前值顯示在控制台的主權模型頁。

## 用 MCP 伺服器

設定 `GPUTW_MODEL_KEY` 後，MCP 伺服器會多出 `list-models`、`create-video`、`get-video`、`download-video`、`cancel-video`、`transcribe-audio`、`synthesize-speech`（見 [12](./12-mcp.md)）。對話模型直接用 OpenAI SDK 即可。

## 相關文件

- 官方：https://gputw.ai/zh-TW/docs/model-api 、https://gputw.ai/zh-TW/models
- [09 · 帳務](./09-account-billing-teams.md) ｜ [12 · MCP](./12-mcp.md)
