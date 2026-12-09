# 金鑰管理、平台狀態提醒與 Skill 安裝：設計規格

日期：2026-12-08。用詞依 [GLOSSARY.md](../../../GLOSSARY.md)，重大取捨見 [ADR 0001](../../adr/0001-keys-in-credential-manager.md) 與 [ADR 0002](../../adr/0002-native-win32-key-manager.md)。

## 1. 範圍與分期

三個功能彼此獨立，分成三份實作計畫，依序交付：

1. **共用基礎與金鑰管理**：介面語言、`gputw-mcp-cli.exe`、管理視窗（金鑰分頁）、具名金鑰、連線登記。
2. **平台狀態與公告**：只改動通知區行程。依賴第 1 期的介面語言模組。
3. **Skill 安裝**：CLI 指令、管理視窗的 Skill 分頁、打包流程。依賴第 1 期的 CLI 與管理視窗。

不做：模型金鑰 `GPUTW_MODEL_KEY`；注入或改寫 MCP 訊息（啟動器只轉送 stdio）；自動寫入 `~/.codex/config.toml`；GPUI 或其他 GUI 框架；Skill 的移除指令；Gemini、Cursor、Copilot 說明檔的修改。

## 2. 共用基礎

### 2.1 兩個執行檔

| 執行檔 | 子系統 | 用途 |
| --- | --- | --- |
| `gputw-mcp.exe` | GUI | `--stdio`（MCP 用戶端）；無參數或 `--keys` 開啟管理視窗；`--version`、`--check-updates` 不變 |
| `gputw-mcp-cli.exe` | 主控台 | `key …`、`skill …`、`connections`；所有指令支援 `--json` |

- 兩者由同一個 crate 產生（兩個 `[[bin]]`），共用程式模組。
- `gputw-mcp.exe` 收到 `key` 或 `skill` 參數時，以 MessageBox 指向 `gputw-mcp-cli.exe`；`gputw-mcp-cli.exe` 收到 `--stdio` 時拒絕執行並指向 `gputw-mcp.exe`。
- 不新增任何 crate。只開啟 `windows-sys` 0.61 需要的 feature（Credentials、Controls、DataExchange、Globalization、Console 等）。

### 2.2 介面語言

- `GetUserDefaultUILanguage` 對應到繁體中文（zh-TW、zh-HK、zh-MO、zh-Hant）時用繁中，其他一律英文。適用通知區選單、通知、管理視窗、CLI 文字。
- 平台公告內容有中、英、日三語：Windows 顯示語言為繁中用中文、日文用日文，其他用英文。狀態頁網址對應 `/zh-TW/status`、`/ja/status`、`/en/status`。
- 字串集中在單一模組，不寫在 `.rc` 資源裡。

### 2.3 管理視窗「GPUtw MCP 管理」

- 原生 Win32 視窗，獨立行程，單一實例（已開啟時帶到前景）。分頁：「金鑰」、「Skill」（第 3 期加入）。
- 進入點：點兩下 `gputw-mcp.exe`（取代原本的使用說明 MessageBox）、`gputw-mcp.exe --keys`、通知區選單「管理…」。從通知區啟動時以 `CreateProcessW` 開新行程、不繼承任何控制代碼，避免子行程拿到 MCP 管線。
- 管理視窗以 Common Controls 6 與 PerMonitorV2 manifest 顯示。

### 2.4 本機資料

全部放在 `%LOCALAPPDATA%\GPUtw-MCP\`，以「寫入暫存檔再改名」的方式更新，延續現有 `upstream-updates.json` 的作法。設定 `GPUTW_MCP_INSTANCE`（測試群組）時改用以它為名的子資料夾，不碰互動使用者的資料。

| 檔案 | 內容 |
| --- | --- |
| `keys.json` | 每支具名金鑰的非祕密資料：到期日、上次檢測時間與結果、已發出的到期提醒；以及預設金鑰名稱 |
| `platform-status.json` | 已通知過的公告 `id`、上一次的整體平台狀態 |
| `skill-projects.json` | 已安裝 Skill 副本的專案資料夾與釘選狀態 |

## 3. 金鑰管理

### 3.1 存放

- 祕密只存在 Windows 認證管理員：每支具名金鑰一筆 `CRED_TYPE_GENERIC`，target 為 `GPUtw MCP/key/<名稱>`（測試群組加上 `GPUTW_MCP_INSTANCE`），`CRED_PERSIST_LOCAL_MACHINE`（不漫遊）。
- 認證管理員是「金鑰存在與否」的唯一依據。`keys.json` 裡有、認證管理員沒有的項目，讀取時清除。
- 名稱規則：`^[a-z0-9][a-z0-9_-]{0,31}$`。
- 輪替：新金鑰以同一名稱取代舊金鑰，到期日與檢測紀錄重設。

### 3.2 連線使用哪支金鑰

`--stdio` 啟動時依序採用，第一個找到的就用：

1. `--key <名稱>`：從認證管理員取出。**找不到時拒絕啟動**：stderr 寫明原因與修正方式（`gputw-mcp-cli key add <名稱>`），結束碼非 0，並發出通知。不改用其他金鑰。
2. 用戶端設定的 `GPUTW_API_KEY` 環境變數。
3. 預設金鑰（從認證管理員取出）。
4. `HKCU\Environment` 的 `GPUTW_API_KEY`（現行行為）。
5. 都沒有：不帶金鑰啟動，只能查公開目錄（現行行為）。

決定好的金鑰一律寫入 worker 的 `GPUTW_API_KEY`，覆蓋繼承來的值。

### 3.3 到期與有效性

- 到期日：第一版由使用者在新增或輪替時手動填寫，可留空（不會到期）。等 GPUtw 確認 `GET /api-keys` 的格式後，再改成自動讀取（見第 7 節）。
- 有效性探測：`GET https://api.gputw.ai/api/auth/me`，`Authorization: Bearer`，需 `User-Agent`。只走 HTTPS，不跟隨轉址（10/13 事故就是轉址把授權標頭丟掉）。
  - 2xx：有效。
  - 401：**金鑰無效**（不推論為過期）。
  - 403：權限不足（金鑰有效但缺少 scope）。
  - 其他或網路錯誤：無法連線 GPUtw，不改變上一次的結果。
- 檢測時機：
  - 每次連線啟動時，檢查該連線使用的具名金鑰：比對到期日，並在上次探測超過 1 小時時重新探測。探測在背景進行，不延後 worker 啟動。
  - 新增、輪替、手動「檢查狀態」時。
  - 管理視窗開啟或執行 `key list --check` 時，檢查全部具名金鑰，每支每天最多一次。不在背景輪詢全部金鑰。
- 金鑰無效或已過到期日時，連線照常啟動，同時發出通知。
- 到期提醒：到期前 14 天、3 天、當天各一次，同一支金鑰的同一個時間點只提醒一次（記在 `keys.json`）。

### 3.4 連線登記

每個 `--stdio` 行程在 `HKCU\Software\GPUtw-MCP\Connections\<PID>-<建立時間>` 建立揮發性（`REG_OPTION_VOLATILE`）機碼，記錄用戶端程式名稱、使用的金鑰名稱與來源（`--key`、用戶端環境變數、預設金鑰、登錄檔、無），不記錄祕密。行程結束時刪除；登出後 Windows 自動清除。讀取時以 PID 與建立時間驗證行程仍存在，並清除文字中的控制字元與雙向文字字元。

### 3.5 CLI（`gputw-mcp-cli.exe`）

結束碼：0 成功、1 錯誤、2 用法錯誤、3 找不到、4 金鑰無效、5 無法連線、6 使用者取消。`--json` 輸出帶 `schemaVersion`。

| 指令 | 說明 |
| --- | --- |
| `key list [--check]` | 名稱、是否預設、金鑰結尾、到期日、狀態、使用中連線數 |
| `key add <名稱> [--expires <yyyy-mm-dd>\|never] [--default] [--stdin] [--no-check]` | 主控台下以不回顯方式輸入金鑰；`--stdin` 從標準輸入讀；標準輸入不是主控台又沒有 `--stdin` 時，開 GUI 輸入框（讓 AI 助理能代為執行，又看不到金鑰） |
| `key rotate <名稱> […]` | 同上，取代既有金鑰 |
| `key rename <舊> <新>` | 預設標記一併移過去，並提醒用 `--key <舊>` 登錄的用戶端要改 |
| `key remove <名稱> [--yes]` | 互動時要確認；非互動且沒有 `--yes` 時以結束碼 2 拒絕 |
| `key default [<名稱>\|--clear]` | 顯示、設定或清除預設金鑰 |
| `key check [<名稱>\|--all]` | 立即探測 |
| `key expires <名稱> <yyyy-mm-dd>\|never` | 修改到期日 |
| `key command [<名稱>] [--client codex\|json]` | 印出 MCP 登錄指令；不指定名稱時產生使用預設金鑰的指令（不帶 `--key`） |
| `key resolve [--key <名稱>]` | 說明 `--stdio` 此刻會用哪支金鑰、來源為何 |
| `key import-env [--remove-env]` | 把 `HKCU\Environment` 的 `GPUTW_API_KEY` 匯入成具名金鑰 |
| `connections` | 列出目前的連線 |

### 3.6 管理視窗：金鑰分頁

- 說明文字與〈如何取得金鑰〉連結。
- 偵測到 `HKCU\Environment` 有 `GPUTW_API_KEY` 時顯示橫幅與 [匯入為具名金鑰…]；匯入後詢問是否刪除舊值，預設按鈕為「保留」。
- 執行檔位在 `%TEMP%` 時顯示紅色橫幅，請使用者先解壓縮到固定資料夾，並停用複製登錄指令。
- 沒有金鑰時顯示三步驟引導：新增金鑰 → 連接到 AI 工具 → 在 AI 工具中試用。
- 金鑰清單欄位：名稱｜預設｜到期日｜狀態｜金鑰結尾｜使用中。
- 按鈕：新增金鑰…｜更換金鑰…｜重新命名…｜設為預設｜移除…｜檢查狀態｜連接到 AI 工具…
- 下方「使用中的連線」清單：用戶端｜金鑰｜來源｜開始時間；視窗開著時每 2 秒更新。
- **新增／更換**對話框：名稱、金鑰（`ES_PASSWORD`，沒有顯示金鑰的功能；下方顯示「已輸入：gputw_live_…a1b2（43 字元）」）、到期日（日期選擇器，可選「不會到期」）、「設為預設金鑰」、「儲存後清除剪貼簿」。貼上時去除空白、引號、`GPUTW_API_KEY=`、`Bearer ` 前綴。儲存時先探測：401 時詢問 [返回修改]（預設）或 [仍要儲存]；網路錯誤時可儲存，狀態標為「未檢查」。
- **連接到 AI 工具**：選預設金鑰或某支具名金鑰、選用戶端（Codex 或 JSON），顯示唯讀登錄指令與 [複製]。指令不含金鑰本身。
- **移除**：確認框預設按鈕為 [取消]，說明「只會從這台電腦刪除，GPUtw 上的金鑰仍然有效」。移除預設金鑰時接著詢問改用哪支當預設。

### 3.7 通知區選單

只顯示，不修改帳號相關設定：

- 狀態行（現有）。
- 「金鑰：school」（這個圖示所屬連線使用的金鑰名稱與狀態；金鑰無效或即將到期時加註）。
- 「管理…」：開啟管理視窗。
- 第 2 期加入平台狀態與平台公告項目。

## 4. 平台狀態與公告

- 資料來源：`https://api.gputw.ai/api/config/status`（公告）與 `/api/config/status/uptime`（整體與元件狀態）。無公開文件，讀取或解析失敗時靜默略過。
- 只有擁有通知區圖示的行程輪詢：取得圖示時檢查一次，之後每 10 分鐘一次。
- 狀態等級：`operational` < `degraded` < 其他任何值（服務受影響）。`nodata` 不參與比較。
- 通知規則：
  - 新出現的進行中公告：每個 `id` 只處理一次。`important: true` 跳氣球通知；一般公告不跳通知，只計入選單。
  - 整體狀態等級變差時通知，恢復為 `operational` 時再通知一次。
  - 歷史公告不通知。
  - 第一次執行（沒有 `platform-status.json`）時，把當下所有進行中公告記為已處理，只對重要公告通知。
- 選單：「平台狀態：正常運作／效能降低／服務受影響」；「平台公告 (N)」子選單列出進行中公告標題。點擊任一項或點擊氣球通知，開啟對應語言的狀態頁。
- 公告文字依 2.2 的語言規則挑選；挑到的語言欄位為空時改用英文，再改用中文。

## 5. Skill 安裝

### 5.1 內容來源與打包

- 打包時取得 `upstream.json` 固定的 GPUtw-Skill commit，驗證雜湊後放進套件的 `skill\` 資料夾。雜湊值記在 `upstream.json`，由 `update-upstream.ps1` 產生。
- 只收錄：`SKILL.md`、`guides/`、`references/`、`scripts/`、`commands/`、授權檔。不收錄 `mcp/`、`.github/`、`.claude-plugin/`、`.agents/plugins/`。
- 要取得新版 skill，就換新的套件（與 MCP 更新相同）。

### 5.2 安裝位置

| `--agent` | 位置 |
| --- | --- |
| `claude` | `<專案>/.claude/skills/gputw/`；`commands/gputw-*.md` 另外複製到 `<專案>/.claude/commands/` |
| `codex`、`gemini` | `<專案>/.agents/skills/gputw/`（兩者共用，只裝一份） |

預設為三者全選。

### 5.3 標記檔與逐檔更新

- 每個 Skill 副本的資料夾裡有 `.gputw-skill.json`：schema 版本、Skill 版本與 commit、每個受管檔案「安裝時的 SHA-256」。`.claude/commands/` 的檔案記在 `.claude/skills/gputw/.gputw-skill.json` 裡。
- 沒有標記檔的資料夾完全不碰（例如使用者自己 clone 的）。目的地已存在但沒有標記檔時，安裝拒絕並說明原因。
- 更新時逐檔判斷：

| 本機狀況 | 預設行為 |
| --- | --- |
| 與安裝時相同 | 更新為新版 |
| 已被修改（本地修改） | 保留，列入報告 |
| 已被刪除 | 不重新放回 |
| 新版已移除、本機未修改 | 刪除 |
| 新版已移除、本機已修改 | 保留 |
| 使用者自行新增的檔案 | 永遠不碰 |

- `--force <檔案>` 或 `--force-all` 才覆蓋本地修改。兩者都不會降版。
- 副本來自較新的套件（**比套件新**）時，較舊的套件不會更新它：`skill update <專案>` 回報錯誤 `newer`，`skill update --all` 與「全部更新」把它列為略過、不算失敗。只有 `skill update <專案> --downgrade` 會換回這個套件的版本；`--downgrade` 不能搭配 `--all`，管理視窗也不提供降版。專案裡任何一個副本比套件新，整個專案就視為比套件新；較舊的套件也不會在這種專案安裝任何副本。
- 新舊版本混雜時不自動處理，在報告與管理視窗標示，例如「1.4.0（3 個檔案保留本地修改）」。
- 標記檔只在更新成功後改寫：被保留的檔案沿用舊的安裝雜湊，下次更新仍判定為本地修改。

### 5.4 專案清單與釘選

- `skill-projects.json` 只記在本機。標記檔留在專案裡，可以提交到 git，隊友在自己的電腦上一樣能逐檔比對。
- 釘選的專案在 `skill update --all` 時略過，管理視窗也不標示「可更新」；只有 `skill update <專案>` 會更新它。
- 清單中的資料夾不存在或標記檔消失時，從清單移除，不報錯。

### 5.5 CLI

| 指令 | 說明 |
| --- | --- |
| `skill install <專案> [--agent claude,codex,gemini]` | 安裝並加入專案清單 |
| `skill update <專案> [--force <檔案>…\|--force-all] [--downgrade]` | 逐檔更新；`--downgrade` 才會換回較舊的 Skill |
| `skill update --all [--force-all]` | 更新清單中所有未釘選、不比套件新的專案 |
| `skill status [<專案>]` | 版本、可更新、本地修改清單、釘選 |
| `skill diff <專案> [<檔案>]` | 顯示本地修改與套件內版本的差異 |
| `skill pin <專案>` / `skill unpin <專案>` | 釘選或解除 |
| `skill list` | 列出專案清單 |

### 5.6 管理視窗：Skill 分頁

清單欄位：專案資料夾｜AI 工具｜版本｜狀態（最新／可更新／有本地修改／已釘選／比套件新；依序以已釘選、比套件新、可更新、有本地修改、最新為優先）。按鈕：安裝到資料夾…｜更新｜全部更新｜釘選／解除釘選｜開啟資料夾。選到比套件新的專案時「更新」停用；「全部更新」略過它並在結果中註明原因。

## 6. 安全規則

- 所有模式在 `main()` 一開始呼叫 `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)`；保留 `/DEPENDENTLOADFLAG:0x800`。不載入 `credui.dll`。
- 金鑰不從命令列參數接收；任何形如 `gputw_live_…` 的參數一律拒絕，錯誤訊息不回顯內容。
- 介面、紀錄、`--json`、剪貼簿都不出現完整金鑰，只顯示結尾 4 碼。
- 用過的金鑰緩衝區清零；對話框關閉前清空編輯框。
- 探測與狀態查詢的主機在編譯時固定，只走 HTTPS，不跟隨轉址。
- Skill 安裝只寫入 5.2 列出的位置，拒絕符號連結與 junction，路徑必須在專案資料夾之內。

## 7. 待 GPUtw 確認

信件已由使用者寄出（或待寄）。確認前，第一版依本規格運作：

1. `GET /api/api-keys` 是否回傳 `expiresAt`、能否辨識目前呼叫的金鑰 → 確認後加入自動讀取到期日。
2. 沒有 `keys:manage` 的金鑰該用哪支端點探測 → 目前用 `/api/auth/me`。
3. 過期與撤銷時的狀態碼 → 目前 401 一律顯示「金鑰無效」。
4. `/api/config/status` 是否能當公開 API → 目前靜默降級。

## 8. 測試策略

- 單元測試（`cargo test`）：金鑰選用順序、名稱驗證、貼上清理、到期提醒門檻、狀態等級比較、公告去重、Skill 逐檔更新的每一種情況、語言對應。網路與認證管理員以 trait 抽換。
- 整合測試（`tests/`，Python）：以 `GPUTW_MCP_INSTANCE` 隔離，驗證 `--key` 不存在時拒絕啟動、CLI 新增／列出／移除金鑰、Skill 安裝與更新。
- 待實測：Codex 沙箱模式下 `CredReadW` 是否可用（第 1 期第一個任務）。
