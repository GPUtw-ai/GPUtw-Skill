# Codex 沙箱中的 CredReadW 實測

日期：2026-12-08。工具：`tray/examples/cred_spike.rs`。Codex 版本：`codex-cli 0.167.1`。
沙箱設定：`~/.codex/config.toml` 的 `[windows] sandbox = "elevated"`；另以 `-c windows.sandbox=elevated` 與 `-c windows.sandbox=unelevated` 各測一次（`codex features list` 中舊旗標 `experimental_windows_sandbox`、`elevated_windows_sandbox` 皆已移除）。互動使用者 SID：`S-1-5-21-…-1001`。

| 情境 | 沙箱模式 | error | blobBytes | SID 與互動使用者相同 | integrity | controlWrite | 視窗可見 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 一般 PowerShell | 無 | 0 | 34 | 是 | 0x2000 | — | — |
| `codex exec --sandbox workspace-write` | elevated | 1168 | 0 | 否（`S-1-5-21-…-1004`，`codexsandboxoffline`） | 0x2000 | refused:5 | — |
| `codex exec --sandbox read-only` | elevated | 1168 | 0 | 否（`S-1-5-21-…-1004`） | 0x2000 | refused:5 | — |
| `codex exec --sandbox workspace-write` / `read-only` | unelevated | （無資料） | — | — | — | — | — |
| `codex sandbox -- <工具> read`（Windows 受限權杖） | elevated（設定檔預設） | 1168 | 0 | 否（`S-1-5-21-…-1004`） | 0x2000 | refused:5 | 不可見 |
| `codex sandbox -c windows.sandbox=unelevated -- <工具> read` | unelevated | 0 | 34 | 是 | 0x2000 | refused:5 | 不可見 |
| Codex 以 MCP 伺服器啟動 | elevated | 0 | 34 | 是 | 0x2000 | written（沒有沙箱，不納入結論） | — |
| Codex 以 MCP 伺服器啟動 | unelevated | 0 | 34 | 是 | 0x2000 | written（沒有沙箱，不納入結論） | — |

說明：

- elevated 沙箱中，`whoami /user /groups` 顯示行程以本機帳號 `codexsandboxoffline`（群組 `CodexSandboxUsers`）執行，完整性等級為 Medium，沒有 AppContainer、也沒有 Low Mandatory Level。它讀的是自己那個帳號的認證管理員，所以得到 1168（`ERROR_NOT_FOUND`），不是 1312 或 5。
- `codex exec` 搭配 unelevated 沙箱時，沙箱內連 PowerShell 都無法啟動（`CreateProcessAsUserW failed: 5`），沒有取得 `cred_spike` 的輸出；改以 `codex sandbox -c windows.sandbox=unelevated` 直接執行，該模式使用受限權杖、仍是互動使用者的 SID，能讀到金鑰（error 0），但在工作區外的寫入仍被拒（refused:5），確認有隔離。
- MCP 伺服器行程不在沙箱內（`controlWrite` 為 `written`，SID 為互動使用者），因此讀得到，但這不代表沙箱中的行程。
- 視窗：以 `codex sandbox` 啟動 `window` 後，在互動桌面上 15 秒內用 `FindWindow` 找不到標題 `cred_spike` 的視窗，但行程確實卡在訊息框上（需強制結束），判斷為開在沙箱專用桌面，記為「不可見」。此項由程式判斷，未經肉眼確認。
- 測試用的 `GPUtw MCP spike/credread` 認證與暫存檔已於測試後刪除。

## 結論

- **D. 沙箱以另一個帳號執行，或看到的是空的認證管理員（1168，SID 與互動使用者不同）。** `--key` 會以「找不到具名金鑰」拒絕啟動，訊息已提到沙箱的情況（Task 12 的 `key_missing_refuse`）；`KeyManager::load` 在認證管理員一支金鑰都列不出來時不改寫 `keys.json`（Task 11），所以沙箱中的執行不會清掉預設金鑰與提醒紀錄。README 說明：沙箱中的 AI 工具請在用戶端設定 `GPUTW_API_KEY`，不要在沙箱中執行 `gputw-mcp-cli key add`（金鑰會存進沙箱帳號）。

另記：沙箱中開出的視窗不可見（見上）。README 說明請 AI 助理不要在沙箱中執行 `key add`／`key rotate`（GUI 輸入框會等不到輸入，直到逾時取消）。補充：Codex 的 `unelevated` 模式與 MCP 伺服器行程仍是互動使用者的帳號，讀取不受影響；結論 D 針對的是目前設定檔使用的 `elevated` 模式。
