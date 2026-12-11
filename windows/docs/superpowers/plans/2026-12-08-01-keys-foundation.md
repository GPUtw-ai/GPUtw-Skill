# 第 1 期：共用基礎與金鑰管理 實作計畫

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 依設計規格第 2 節與第 3 節，交付兩個執行檔、介面語言模組、「GPUtw MCP 管理」視窗（金鑰分頁）、本機資料檔，以及完整的具名金鑰管理（認證管理員存放、連線選用、到期與有效性檢測、連線登記、CLI、通知區選單與通知）。

**Architecture:** `tray/` crate 改成「一個 library ＋ 兩個 `[[bin]]`」：`gputw-mcp.exe`（GUI 子系統，`--stdio` 與管理視窗）和 `gputw-mcp-cli.exe`（主控台子系統）。純邏輯（名稱驗證、貼上清理、到期提醒、金鑰選用順序、`keys.json`、CLI 參數）放在可單元測試的模組，透過 `Vault`、`Prober`、`Clock`、`LegacyEnv`、`Prompt` trait 與 `DataDir` 根目錄抽換認證管理員、HTTP、時鐘、登錄檔與檔案系統。Win32 介面只用 `windows-sys` 0.61，視窗以程式建立原生控制項，不用對話框資源。

**Tech Stack:** Rust 2021（工具鏈 1.91.0 MSVC）、`windows-sys` 0.61.2、`serde_json` 1、`embed-resource` 3.0（建置）、Python 3.10+ `unittest`（整合測試）、PowerShell 7（打包）。

## Global Constraints

- 設計規格 `docs/superpowers/specs/2026-12-08-keys-status-skill-design.md` 的決定一律照做，不重新討論。用詞依 `GLOSSARY.md`：**金鑰**（不用 token、密鑰）、**具名金鑰**（不用 profile、帳號）、**預設金鑰**、**到期日**（不用有效期限）、**金鑰無效**（原因不明時不寫「金鑰過期」）、**連線狀態**。
- Rust edition 2021；工具鏈 `1.91.0-x86_64-pc-windows-msvc`。
- 不新增任何 crate。只用既有的 `windows-sys = "0.61.2"`、`serde_json = "1"`、建置用 `embed-resource = "3.0"`。只加 `windows-sys` feature；`Cargo.lock` 不可變動（每個 cargo 指令都帶 `--locked`）。
- 每個任務結束前，以下三個指令都必須通過（從 repo 根目錄執行，讓 `.cargo/config.toml` 的 `+crt-static` 生效）：
  - `cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all -- --check`
  - `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml`
  - `cargo +1.91.0 clippy --locked --manifest-path tray/Cargo.toml --all-targets -- -D warnings`
- 文件與說明文字用台灣繁體中文；程式碼、識別字、指令用英文。介面字串全部集中在 `tray/src/text.rs`，不寫進 `.rc` 資源。
- 介面語言：`GetUserDefaultUILanguage` 為 `0x0404`（zh-TW）、`0x0C04`（zh-HK）、`0x1404`（zh-MO）、`0x7C04`（zh-Hant）時用繁體中文，其他一律英文。
- 金鑰名稱規則：`^[a-z0-9][a-z0-9_-]{0,31}$`。
- 認證管理員：每支具名金鑰一筆 `CRED_TYPE_GENERIC`，target `GPUtw MCP/key/<名稱>`；設定 `GPUTW_MCP_INSTANCE` 時為 `GPUtw MCP.<instance>/key/<名稱>`；`CRED_PERSIST_LOCAL_MACHINE`。認證管理員是「金鑰存在與否」的唯一依據。
- 本機資料：`%LOCALAPPDATA%\GPUtw-MCP\`；設定 `GPUTW_MCP_INSTANCE` 時為 `%LOCALAPPDATA%\GPUtw-MCP\<instance>\`。一律寫入暫存檔再改名。
- 連線登記：`HKCU\Software\GPUtw-MCP\Connections\<PID>-<建立時間>`（`REG_OPTION_VOLATILE`）；設定 `GPUTW_MCP_INSTANCE` 時為 `HKCU\Software\GPUtw-MCP\Instances\<instance>\Connections\<PID>-<建立時間>`。不記錄祕密。
- `--stdio` 選用金鑰順序：`--key <名稱>`（找不到就拒絕啟動，不改用其他金鑰）→ 用戶端的 `GPUTW_API_KEY` → 預設金鑰 → `HKCU\Environment` 的 `GPUTW_API_KEY` → 無。決定好的金鑰一律寫入 worker 的 `GPUTW_API_KEY`。
- 有效性探測：`GET https://api.gputw.ai/api/auth/me`、`Authorization: Bearer`、`User-Agent: GPUtw-MCP-Windows/<版本>`、只走 HTTPS、不跟隨轉址、逾時 5 秒。2xx＝有效、401＝金鑰無效、403＝權限不足、其他或網路錯誤＝無法連線 GPUtw（不改變上一次結果）。
- 檢測時機：連線啟動時對該連線的具名金鑰，上次探測超過 1 小時才重新探測（背景執行）；管理視窗開啟與 `key list --check` 時每支每天最多一次；新增、輪替、手動檢查時立即探測。
- 到期提醒：到期前 14 天、3 天、當天各一次，記在 `keys.json`。
- CLI 結束碼：0 成功、1 錯誤、2 用法錯誤、3 找不到、4 金鑰無效、5 無法連線、6 使用者取消。`--json` 輸出都帶 `"schemaVersion": 1`。
- 安全規則：兩個執行檔在 `main()` 一開始呼叫 `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)`；保留 `/DEPENDENTLOADFLAG:0x800`；不載入 `credui.dll`（不使用任何 `CredUI*` 或 `CredPack*` API）；任何參數含 `gputw_live_`（不分大小寫）一律拒絕且不回顯；介面、紀錄、`--json`、剪貼簿只出現金鑰結尾 4 碼；用過的金鑰緩衝區清零，對話框關閉前清空編輯框；保留 `UNSAFE_NODE_VARIABLES` 清除與 WinHTTP 的 `WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION | WINHTTP_DISABLE_REDIRECTS`。
- 每個任務最後一步是 commit，commit 訊息最後一行必須是：`Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`。
- 編寫程式時遵守 clippy 1.91 預設規則，常見陷阱：`format!` 參數要內嵌（`format!("{name}")`）、無號整數用 `is_multiple_of`、不要寫 `const X: &'static str`、`#[cfg(test)] mod tests` 必須在檔案最後。

---

## File Structure

| 路徑 | 狀態 | 責任 |
| --- | --- | --- |
| `tray/Cargo.toml` | 修改 | `[lib]`、兩個 `[[bin]]`、新增 `windows-sys` feature |
| `tray/build.rs` | 修改 | 嵌入 manifest、`/MANIFEST:NO` |
| `tray/windows.rc` | 修改 | 加入 `RT_MANIFEST` |
| `tray/gputw-mcp.manifest` | 新增 | Common Controls 6、PerMonitorV2、asInvoker |
| `tray/examples/cred_spike.rs` | 新增 | 第 1 個任務的沙箱實測工具 |
| `tray/src/lib.rs` | 新增 | 模組清單 |
| `tray/src/main.rs` | 修改 | `gputw-mcp.exe` 進入點與參數分派 |
| `tray/src/bin/gputw-mcp-cli.rs` | 新增 | `gputw-mcp-cli.exe` 進入點 |
| `tray/src/win.rs` | 新增 | `Handle`、具名物件擁有者檢查、`wide`、DLL 搜尋強化、MessageBox |
| `tray/src/instance.rs` | 新增 | `GPUTW_MCP_INSTANCE` 驗證 |
| `tray/src/args.rs` | 新增 | 拒絕含金鑰的參數 |
| `tray/src/lang.rs` | 新增 | 介面語言與公告語言對應 |
| `tray/src/text.rs` | 新增 | 全部介面字串（繁中／英文） |
| `tray/src/clock.rs` | 新增 | `Date`、`Clock` trait、本地時間格式 |
| `tray/src/data.rs` | 新增 | `DataDir`：資料夾位置、JSON 讀寫（暫存檔再改名） |
| `tray/src/http.rs` | 新增 | WinHTTP GET（自 `updates.rs` 抽出） |
| `tray/src/keys/mod.rs` | 新增 | 金鑰子模組清單 |
| `tray/src/keys/name.rs` | 新增 | `KeyName` |
| `tray/src/keys/secret.rs` | 新增 | `Secret`、貼上清理、清零 |
| `tray/src/keys/vault.rs` | 新增 | `Vault` trait、`CredentialVault` |
| `tray/src/keys/store.rs` | 新增 | `keys.json` |
| `tray/src/keys/probe.rs` | 新增 | `Probe`、`Prober` trait、`GpuTwProber` |
| `tray/src/keys/status.rs` | 新增 | `KeyState`、到期提醒門檻 |
| `tray/src/keys/manager.rs` | 新增 | `KeyManager`：新增、輪替、改名、移除、預設、檢測 |
| `tray/src/keys/legacy.rs` | 新增 | `HKCU\Environment` 的 `GPUTW_API_KEY` |
| `tray/src/keys/resolve.rs` | 新增 | `--stdio` 金鑰選用順序 |
| `tray/src/connections.rs` | 新增 | 連線登記（揮發性機碼） |
| `tray/src/notice.rs` | 新增 | 通知（`WM_COPYDATA` 傳給圖示，或暫時圖示） |
| `tray/src/launch.rs` | 新增 | 開啟管理視窗（`CreateProcessW`）與網址 |
| `tray/src/mcp_config.rs` | 新增 | 登錄指令、暫存資料夾判斷 |
| `tray/src/console.rs` | 新增 | 主控台不回顯輸入 |
| `tray/src/cli/mod.rs` | 新增 | CLI 架構、結束碼、`--json` |
| `tray/src/cli/keys.rs` | 新增 | `key …`、`connections` 指令 |
| `tray/src/cli/testing.rs` | 新增 | CLI 測試輔助（只在測試編譯） |
| `tray/src/gui/mod.rs` | 新增 | 共用 GUI 工具（字型、剪貼簿、忙碌等待） |
| `tray/src/gui/form.rs` | 新增 | `Controls`、`Form` trait、模態視窗 |
| `tray/src/gui/dialogs.rs` | 新增 | 詢問、文字輸入、選擇、金鑰輸入框 |
| `tray/src/gui/list.rs` | 新增 | ListView 與分頁控制項工具 |
| `tray/src/gui/manager.rs` | 新增 | 「GPUtw MCP 管理」主視窗與金鑰分頁 |
| `tray/src/gui/key_dialog.rs` | 新增 | 新增／更換金鑰對話框 |
| `tray/src/gui/connect_dialog.rs` | 新增 | 連接到 AI 工具對話框 |
| `tray/src/session.rs` | 修改 | `--key`、選用金鑰、連線登記、背景檢測、通知 |
| `tray/src/tray.rs` | 修改 | 字串、金鑰行、「管理…」、`WM_COPYDATA` |
| `tray/src/updates.rs` | 修改 | 改用 `http.rs` |
| `tests/test_portable.py` | 修改 | 金鑰整合測試 |
| `package-windows.ps1` | 修改 | 打包 `gputw-mcp-cli.exe` |
| `README.md`、`README.zh-TW.md`、`README.ja.md`、`README.ko.md` | 修改 | 金鑰使用說明 |
| `docs/superpowers/spikes/2026-12-08-credread-codex-sandbox.md` | 新增 | 第 1 個任務的實測紀錄 |

---

### Task 1: 實測 Codex 沙箱中的 `CredReadW`

這是規格第 8 節列出的待實測項目。結果決定 README 的說明方式；程式本身在後續任務一律處理「認證管理員無法使用」的情況（`vault::is_unavailable`、`ResolveError::Unreadable`），所以無論結果如何，後續任務都不需要改動。

**Files:**
- Modify: `tray/Cargo.toml`（加入 `Win32_Security_Credentials` feature）
- Create: `tray/examples/cred_spike.rs`
- Create: `docs/superpowers/spikes/2026-12-08-credread-codex-sandbox.md`

**Interfaces:**
- Consumes: 無。
- Produces: `windows-sys` feature `Win32_Security_Credentials`（Task 7 使用）；實測紀錄檔，結論為 A、B、C、D 之一（定義見 Step 7）。

- [ ] **Step 1: 加入 feature**

把 `tray/Cargo.toml` 的 `[dependencies]` 改成：

```toml
[dependencies]
serde_json = "1"
windows-sys = { version = "0.61.2", features = [
    "Win32_Foundation", "Win32_Graphics_Gdi", "Win32_Networking_WinHttp", "Win32_Security",
    "Win32_Security_Authorization", "Win32_Security_Credentials",
    "Win32_System_JobObjects", "Win32_System_LibraryLoader", "Win32_System_Registry",
    "Win32_System_Threading",
    "Win32_UI_Shell", "Win32_UI_WindowsAndMessaging",
] }
```

- [ ] **Step 2: 寫實測工具**

建立 `tray/examples/cred_spike.rs`：

```rust
//! Checks whether a process can read Windows Credential Manager.
//!
//! `cred_spike write` stores a throwaway generic credential, `cred_spike read [<report>
//! [<control-file>]]` reads it and prints (and optionally writes) a JSON line,
//! `cred_spike window` shows a message box, and `cred_spike delete` removes the credential.
//! Every line also names the account (user SID) and integrity level the process runs as.
//! When `<control-file>` is given, `read` also tries to create it; a working sandbox must
//! refuse that write when the file is outside the workspace.

use std::env;
use std::fs;
use std::process::ExitCode;
use std::ptr::null_mut;
use windows_sys::core::PWSTR;
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, LocalFree, HANDLE};
use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows_sys::Win32::Security::Credentials::{
    CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE,
    CRED_TYPE_GENERIC,
};
use windows_sys::Win32::Security::{
    GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TokenIntegrityLevel,
    TokenUser, PSID, TOKEN_INFORMATION_CLASS, TOKEN_MANDATORY_LABEL, TOKEN_QUERY, TOKEN_USER,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_OK, MB_TOPMOST};

const TARGET: &str = "GPUtw MCP spike/credread";
const VALUE: &str = "gputw-spike-value";

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn write() -> u32 {
    let mut target = wide(TARGET);
    let mut user = wide("spike");
    let mut blob: Vec<u8> = VALUE.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let credential = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: target.as_mut_ptr(),
        CredentialBlobSize: blob.len() as u32,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        UserName: user.as_mut_ptr(),
        ..Default::default()
    };
    if unsafe { CredWriteW(&credential, 0) } == 0 {
        unsafe { GetLastError() }
    } else {
        0
    }
}

fn read() -> (u32, usize) {
    let target = wide(TARGET);
    let mut credential: *mut CREDENTIALW = null_mut();
    if unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut credential) } == 0 {
        return (unsafe { GetLastError() }, 0);
    }
    let size = unsafe { (*credential).CredentialBlobSize } as usize;
    unsafe { CredFree(credential.cast_const().cast()) };
    (0, size)
}

fn delete() -> u32 {
    let target = wide(TARGET);
    if unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) } == 0 {
        unsafe { GetLastError() }
    } else {
        0
    }
}

fn window() -> u32 {
    let text = wide(
        "cred_spike: if you can read this, windows from this process reach your desktop. Click OK.",
    );
    let title = wide("cred_spike");
    unsafe {
        MessageBoxW(
            null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_TOPMOST,
        )
    };
    0
}

fn token_information(class: TOKEN_INFORMATION_CLASS) -> Option<Vec<u64>> {
    let mut token: HANDLE = null_mut();
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return None;
    }
    let mut buffer = vec![0u64; 64];
    let mut length = 0;
    let ok = unsafe {
        GetTokenInformation(
            token,
            class,
            buffer.as_mut_ptr().cast(),
            (buffer.len() * 8) as u32,
            &mut length,
        )
    };
    unsafe { CloseHandle(token) };
    (ok != 0).then_some(buffer)
}

fn sid_text(sid: PSID) -> String {
    let mut text: PWSTR = null_mut();
    if unsafe { ConvertSidToStringSidW(sid, &mut text) } == 0 {
        return "unknown".to_owned();
    }
    let length = (0..)
        .take_while(|&index| unsafe { *text.add(index) } != 0)
        .count();
    let value = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, length) });
    unsafe { LocalFree(text.cast()) };
    value
}

/// The user SID and the integrity level RID (0x2000 medium, 0x1000 low, 0x3000 high).
fn identity() -> (String, String) {
    let user = token_information(TokenUser).map_or_else(
        || "unknown".to_owned(),
        |buffer| sid_text(unsafe { (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid }),
    );
    let integrity = token_information(TokenIntegrityLevel).map_or_else(
        || "unknown".to_owned(),
        |buffer| unsafe {
            let sid = (*buffer.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid;
            let count = u32::from(*GetSidSubAuthorityCount(sid));
            format!(
                "0x{:04X}",
                *GetSidSubAuthority(sid, count.saturating_sub(1))
            )
        },
    );
    (user, integrity)
}

fn control_write(path: &str) -> String {
    match fs::write(path, "sandbox control") {
        Ok(()) => {
            let _ = fs::remove_file(path);
            "written".to_owned()
        }
        Err(error) => format!("refused:{}", error.raw_os_error().unwrap_or(-1)),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let (action, error, size) = match args.first().map(String::as_str) {
        Some("write") => ("write", write(), 0),
        Some("read") => {
            let (error, size) = read();
            ("read", error, size)
        }
        Some("window") => ("window", window(), 0),
        Some("delete") => ("delete", delete(), 0),
        _ => {
            eprintln!(
                "Usage: cred_spike write | read [<report-file> [<control-file>]] | window | delete"
            );
            return ExitCode::from(2);
        }
    };
    let (user, integrity) = identity();
    let control = match (action, args.get(2)) {
        ("read", Some(path)) => control_write(path),
        _ => "skipped".to_owned(),
    };
    let report = format!(
        "{{\"action\":\"{action}\",\"error\":{error},\"blobBytes\":{size},\"pid\":{},\"user\":\"{user}\",\"integrity\":\"{integrity}\",\"controlWrite\":\"{control}\"}}",
        std::process::id()
    );
    println!("{report}");
    if let Some(path) = args.get(1) {
        if let Err(write_error) = fs::write(path, &report) {
            eprintln!("Could not write {path}: {write_error}");
            return ExitCode::FAILURE;
        }
    }
    if error == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
```

- [ ] **Step 3: 建置並確認一般環境可讀**

Run（PowerShell，repo 根目錄）：

```powershell
cargo +1.91.0 build --locked --manifest-path tray/Cargo.toml --example cred_spike
$spike = (Resolve-Path tray/target/debug/examples/cred_spike.exe).Path
& $spike write
& $spike read
whoami /user
```

Expected：兩行 JSON 的 `"error":0`，`read` 那行 `"blobBytes":34`、`"integrity":"0x2000"`，`"user"` 與 `whoami /user` 印出的 SID 相同。把這個 SID 記為「互動使用者 SID」，後面每一列都要和它比對。

- [ ] **Step 4: 在 Codex 沙箱中執行**

Codex 在原生 Windows 上的沙箱要另外開啟，模式也不只一種（可能完全沒有隔離，也可能以另一個本機沙箱帳號執行指令）。所以每次執行都要同時記錄：Codex 版本與使用的沙箱設定、行程的 SID 與完整性等級，以及一個「工作區外的寫入」控制組。控制組寫入成功（`"controlWrite":"written"`）代表這次執行其實沒有沙箱，該列不能拿來下結論。

```powershell
codex --version
codex --help
codex sandbox --help
$control = Join-Path $env:USERPROFILE 'cred-spike-control.txt'
Remove-Item $control -ErrorAction SilentlyContinue
```

先依 `codex --help`、`codex sandbox --help` 與已安裝版本的說明文件，找出開啟 Windows 沙箱的設定（例如 `-c windows.sandbox=elevated` 與 `-c windows.sandbox=unelevated`，或該版本的實驗旗標）。把找到的每一種模式都記成 `$modes` 裡的一項；找不到任何 Windows 沙箱設定時，`$modes` 只放空字串（預設設定），並在紀錄中註明。

```powershell
$modes = @('-c windows.sandbox=elevated', '-c windows.sandbox=unelevated')   # 依上一步找到的設定修改
foreach ($mode in $modes) {
    foreach ($sandbox in 'workspace-write', 'read-only') {
        $tag = ($mode -replace '[^a-z]', '') + "-$sandbox"
        $report = Join-Path $env:TEMP "cred-spike-$tag.json"
        Remove-Item $report -ErrorAction SilentlyContinue
        $extra = if ($mode) { $mode -split ' ' } else { @() }
        codex exec @extra --sandbox $sandbox --skip-git-repo-check "Run this exact PowerShell command and print its output verbatim: & '$spike' read '$report' '$control'; whoami /user /groups"
        "== $mode $sandbox"; Get-Content $report -ErrorAction SilentlyContinue
        Test-Path $control
    }
}
```

`read-only` 沙箱可能無法寫入報告檔，這時以 Codex 輸出中印出的 JSON 為準。每一列記下：`error`、`user`（是否等於互動使用者 SID）、`integrity`、`controlWrite`，以及 `whoami /groups` 是否出現 `Mandatory Label\Low Mandatory Level` 或 AppContainer。若 `codex sandbox --help` 列出 `windows` 子指令，再對每種模式執行 `codex sandbox windows -- $spike read "$env:TEMP\cred-spike-sandbox-windows.json" $control` 並同樣記錄。

- [ ] **Step 5: 讓 Codex 以 MCP 伺服器方式啟動**

Codex 啟動 MCP 伺服器的方式與執行 shell 指令不同，要分開實測。工具不會回應 MCP 協定，Codex 回報 MCP 啟動失敗是預期的；只看報告檔。

```powershell
foreach ($mode in $modes) {
    $tag = ($mode -replace '[^a-z]', '')
    $report = Join-Path $env:TEMP "cred-spike-mcp-$tag.json"
    Remove-Item $report -ErrorAction SilentlyContinue
    $extra = if ($mode) { $mode -split ' ' } else { @() }
    codex exec @extra --sandbox read-only --skip-git-repo-check -c "mcp_servers.credspike.command='$spike'" -c "mcp_servers.credspike.args=['read','$report','$control']" "Reply with OK."
    "== MCP $mode"; Get-Content $report -ErrorAction SilentlyContinue
}
```

- [ ] **Step 6: 沙箱中開出的視窗看不看得到**

`gputw-mcp-cli key add` 在標準輸入不是主控台時會開 GUI 輸入框（規格 3.5），這要求沙箱中的行程能在使用者桌面上顯示視窗。對 Step 4 每一種模式執行：

```powershell
foreach ($mode in $modes) {
    $extra = if ($mode) { $mode -split ' ' } else { @() }
    codex exec @extra --sandbox workspace-write --skip-git-repo-check "Run this exact PowerShell command and print its output verbatim: & '$spike' window"
}
& $spike delete
```

每次執行時看桌面上是否出現標題為 `cred_spike` 的訊息框；出現就按「確定」。30 秒內沒有出現，就在 Codex 中斷這次執行（Ctrl+C），記為「不可見」。

Expected：最後 `delete` 那行 `"error":0`。

- [ ] **Step 7: 記錄結果**

建立 `docs/superpowers/spikes/2026-12-08-credread-codex-sandbox.md`，依實測數值填表（`error`：`0` 表示成功；常見失敗碼 `1168` = `ERROR_NOT_FOUND`（多半是以另一個帳號執行，讀到的是那個帳號的認證管理員）、`1312` = `ERROR_NO_SUCH_LOGON_SESSION`、`5` = `ERROR_ACCESS_DENIED`），並保留恰好一個結論：

```markdown
# Codex 沙箱中的 CredReadW 實測

日期：2026-12-08。工具：`tray/examples/cred_spike.rs`。Codex 版本：（`codex --version` 的輸出）。
沙箱設定：（實際使用的 `-c …` 或旗標；找不到 Windows 沙箱設定時寫明）。互動使用者 SID：（Step 3 的 SID）。

| 情境 | 沙箱模式 | error | blobBytes | SID 與互動使用者相同 | integrity | controlWrite | 視窗可見 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 一般 PowerShell | 無 | 0 | 34 | 是 | 0x2000 | — | — |
| `codex exec --sandbox workspace-write` | | | | | | | |
| `codex exec --sandbox read-only` | | | | | | | — |
| `codex sandbox windows`（有此指令時） | | | | | | | — |
| Codex 以 MCP 伺服器啟動 | | | | | | | — |

（每種沙箱模式各一列。`controlWrite` 為 `written` 的列代表沒有沙箱，不納入結論。）

## 結論

- **A. 全部可讀。** 不需要額外處理。
- **B. 沙箱中的 shell 指令無法讀取（1312 或 5），MCP 伺服器可以。** `--stdio` 照常運作；AI 助理在沙箱中執行 `gputw-mcp-cli` 時會得到「無法使用 Windows 認證管理員」的錯誤（Task 11 的 `vault_unavailable` 字串），README 說明請改在一般終端機或管理視窗操作。
- **C. MCP 伺服器也無法讀取（1312 或 5）。** `--key` 會以「無法讀取金鑰」拒絕啟動並提示在用戶端設定 `GPUTW_API_KEY`（Task 12 的 `key_unreadable_refuse`）；預設金鑰讀取失敗時改用 `HKCU\Environment`。README 說明沙箱中的 AI 工具請用 `GPUTW_API_KEY`。
- **D. 沙箱以另一個帳號執行，或看到的是空的認證管理員（1168，SID 與互動使用者不同）。** `--key` 會以「找不到具名金鑰」拒絕啟動，訊息已提到沙箱的情況（Task 12 的 `key_missing_refuse`）；`KeyManager::load` 在認證管理員一支金鑰都列不出來時不改寫 `keys.json`（Task 11），所以沙箱中的執行不會清掉預設金鑰與提醒紀錄。README 說明：沙箱中的 AI 工具請在用戶端設定 `GPUTW_API_KEY`，不要在沙箱中執行 `gputw-mcp-cli key add`（金鑰會存進沙箱帳號）。

另記：沙箱中開出的視窗是否可見。不可見時，README 說明請 AI 助理不要在沙箱中執行 `key add`／`key rotate`（GUI 輸入框會等不到輸入，直到逾時取消）。

（刪除不適用的結論。）
```

- [ ] **Step 8: 檢查並 commit**

Run：三個 Global Constraints 檢查指令。Expected：全部通過（`cargo test` 也會編譯 examples）。

```powershell
git add tray/Cargo.toml tray/examples/cred_spike.rs docs/superpowers/spikes/2026-12-08-credread-codex-sandbox.md
git commit -m "Record whether Credential Manager works inside the Codex sandbox" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 2: 拆成 library、共用 Win32 工具、測試群組名稱、DLL 搜尋強化

把 `session.rs` 裡的 `Handle`、`event`、`shared` 搬到 `win.rs`，`GPUTW_MCP_INSTANCE` 驗證搬到 `instance.rs`，讓 CLI 與管理視窗也能用。`main()` 一開始呼叫 `SetDefaultDllDirectories`。

**Files:**
- Modify: `tray/Cargo.toml`
- Create: `tray/src/lib.rs`, `tray/src/win.rs`, `tray/src/instance.rs`
- Modify: `tray/src/main.rs`, `tray/src/session.rs:1-168`, `tray/src/tray.rs:1-12,421-423`, `tray/src/updates.rs:1`

**Interfaces:**
- Consumes: 無。
- Produces:
  - `gputw_mcp::win::Handle`：`pub fn new(handle: HANDLE) -> io::Result<Handle>`、`pub fn raw(&self) -> HANDLE`、`pub fn is_set(&self) -> io::Result<bool>`、`pub fn signal(&self)`；`Drop` 關閉控制代碼；`Send + Sync`。
  - `gputw_mcp::win::event(name: Option<&[u16]>) -> io::Result<Handle>`（手動重設、初始未觸發）。
  - `gputw_mcp::win::shared(object: Handle) -> io::Result<Handle>`（擁有者必須是目前帳號）。
  - `gputw_mcp::win::wide(text: &str) -> Vec<u16>`（含結尾 NUL）。
  - `gputw_mcp::win::harden_dll_search() -> io::Result<()>`。
  - `gputw_mcp::instance::VARIABLE: &str = "GPUTW_MCP_INSTANCE"`、`validate(value: &str) -> io::Result<Option<String>>`、`current() -> io::Result<Option<String>>`、`suffix() -> io::Result<String>`（`""` 或 `".<name>"`）。

- [ ] **Step 1: 寫測試**

建立 `tray/src/instance.rs`，先只放測試與簽章：

```rust
//! `GPUTW_MCP_INSTANCE` names an isolated test group. Shared names, files, credentials and
//! registry entries carry it so tests never touch the interactive user's state.

use std::env;
use std::io;

pub const VARIABLE: &str = "GPUTW_MCP_INSTANCE";
const MAX_LENGTH: usize = 64;

pub fn validate(value: &str) -> io::Result<Option<String>> {
    let _ = (value, MAX_LENGTH);
    Err(io::Error::other("not implemented"))
}

pub fn current() -> io::Result<Option<String>> {
    match env::var(VARIABLE) {
        Ok(value) => validate(&value),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(env::VarError::NotUnicode(_)) => Err(invalid()),
    }
}

pub fn suffix() -> io::Result<String> {
    Ok(current()?.map(|name| format!(".{name}")).unwrap_or_default())
}

fn invalid() -> io::Error {
    io::Error::other("Invalid GPUTW_MCP_INSTANCE")
}

#[cfg(test)]
mod tests {
    use super::validate;

    #[test]
    fn empty_instance_means_the_interactive_user() {
        assert_eq!(validate("").unwrap(), None);
    }

    #[test]
    fn instance_names_allow_letters_digits_hyphen_and_underscore() {
        assert_eq!(validate("test-1_A").unwrap(), Some("test-1_A".to_owned()));
        assert_eq!(validate(&"a".repeat(64)).unwrap(), Some("a".repeat(64)));
    }

    #[test]
    fn instance_names_reject_other_characters_and_long_values() {
        for value in ["a.b", "a b", "a\\b", "名稱", "a/b"] {
            assert!(validate(value).is_err(), "{value}");
        }
        assert!(validate(&"a".repeat(65)).is_err());
    }
}
```

建立 `tray/src/lib.rs`：

```rust
//! Shared code for `gputw-mcp.exe` and `gputw-mcp-cli.exe`.

// The public Win32 helpers take `HWND` and `PCWSTR` values. They are opaque handles and
// string pointers that are only passed on to Win32, never dereferenced in Rust, so marking
// every helper `unsafe` would add noise without adding safety.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

pub mod instance;
pub mod session;
pub mod tray;
pub mod updates;
pub mod win;
```

把 `tray/Cargo.toml` 的 `[package]` 區段之後加入：

```toml
[lib]
name = "gputw_mcp"
path = "src/lib.rs"

[[bin]]
name = "gputw-mcp"
path = "src/main.rs"
```

- [ ] **Step 2: 建立 `win.rs`**

建立 `tray/src/win.rs`（內容自 `session.rs` 第 35-129 行搬來，加上 `wide` 與 `harden_dll_search`）：

```rust
//! Small Win32 helpers shared by every mode.

use std::io;
use std::mem::size_of_val;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{
    CloseHandle, LocalFree, ERROR_SUCCESS, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::Security::Authorization::{GetSecurityInfo, SE_KERNEL_OBJECT};
use windows_sys::Win32::Security::{
    EqualSid, GetTokenInformation, TokenOwner, TokenUser, OWNER_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR, PSID, TOKEN_QUERY,
};
use windows_sys::Win32::System::LibraryLoader::{
    SetDefaultDllDirectories, LOAD_LIBRARY_SEARCH_SYSTEM32,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, GetCurrentProcess, OpenProcessToken, SetEvent, WaitForSingleObject,
};

/// An owned kernel handle, stored as an integer so it can cross threads.
pub struct Handle(usize);

impl Handle {
    pub fn new(handle: HANDLE) -> io::Result<Self> {
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(handle as usize))
    }

    pub fn raw(&self) -> HANDLE {
        self.0 as HANDLE
    }

    pub fn is_set(&self) -> io::Result<bool> {
        match unsafe { WaitForSingleObject(self.raw(), 0) } {
            WAIT_OBJECT_0 => Ok(true),
            WAIT_TIMEOUT => Ok(false),
            _ => Err(io::Error::last_os_error()),
        }
    }

    pub fn signal(&self) {
        unsafe { SetEvent(self.raw()) };
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.raw()) };
    }
}

/// A manual-reset event that starts unsignaled.
pub fn event(name: Option<&[u16]>) -> io::Result<Handle> {
    Handle::new(unsafe { CreateEventW(null(), 1, 0, name.map_or(null(), <[u16]>::as_ptr)) })
}

struct Descriptor(PSECURITY_DESCRIPTOR);

impl Drop for Descriptor {
    fn drop(&mut self) {
        unsafe { LocalFree(self.0) };
    }
}

/// Named objects are shared by every launcher in the logon session. Another account that
/// creates them first could otherwise hold the shutdown event or the tray mutex.
pub fn shared(object: Handle) -> io::Result<Handle> {
    unsafe {
        let mut owner: PSID = null_mut();
        let mut descriptor: PSECURITY_DESCRIPTOR = null_mut();
        let status = GetSecurityInfo(
            object.raw(),
            SE_KERNEL_OBJECT,
            OWNER_SECURITY_INFORMATION,
            &mut owner,
            null_mut(),
            null_mut(),
            null_mut(),
            &mut descriptor,
        );
        if status != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(status as i32));
        }
        let _descriptor = Descriptor(descriptor);

        let mut token = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return Err(io::Error::last_os_error());
        }
        let token = Handle::new(token)?;
        // TOKEN_USER and TOKEN_OWNER both begin with the SID pointer. The default owner can
        // be the Administrators group for an elevated process.
        for class in [TokenUser, TokenOwner] {
            let mut buffer = [0u64; 16];
            let mut length = 0;
            if GetTokenInformation(
                token.raw(),
                class,
                buffer.as_mut_ptr().cast(),
                size_of_val(&buffer) as u32,
                &mut length,
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
            if EqualSid(owner, *buffer.as_ptr().cast::<PSID>()) != 0 {
                return Ok(object);
            }
        }
    }
    Err(io::Error::other(
        "GPUtw MCP shared state in this Windows session belongs to another account",
    ))
}

/// UTF-16 with a terminating NUL.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// Load DLLs requested at run time from System32 only.
pub fn harden_dll_search() -> io::Result<()> {
    if unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
```

- [ ] **Step 3: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml instance`
Expected: 編譯錯誤（`session.rs` 仍定義重複的 `Handle`），或 3 個 `instance` 測試 FAIL。先完成 Step 4 再重跑。

- [ ] **Step 4: 實作 `validate` 並改用共用模組**

把 `tray/src/instance.rs` 的 `validate` 換成：

```rust
pub fn validate(value: &str) -> io::Result<Option<String>> {
    if value.len() > MAX_LENGTH
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(invalid());
    }
    Ok((!value.is_empty()).then(|| value.to_owned()))
}
```

在 `tray/src/session.rs`：

1. 把第 1-24 行的 import 換成：

```rust
use crate::instance;
use crate::tray::{self, Tray};
use crate::win::{event, shared, wide, Handle};
use serde_json::Value;
use std::env;
use std::ffi::OsString;
use std::io::{self, BufRead, BufReader, Write};
use std::mem::size_of_val;
use std::os::windows::ffi::OsStringExt;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::ptr::{null, null_mut};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::JobObjects::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
```

2. 刪除第 35-129 行（`struct Handle` 到 `fn shared` 結束）。
3. 把 `impl Group` 整段換成：

```rust
impl Group {
    fn open() -> io::Result<Self> {
        let suffix = instance::suffix()?;
        let quit = shared(event(Some(&wide(&format!(
            "Local\\GPUtwMcp.Closing{suffix}"
        ))))?)?;
        let owner = shared(Handle::new(unsafe {
            CreateMutexW(
                null(),
                0,
                wide(&format!("Local\\GPUtwMcp.Tray{suffix}")).as_ptr(),
            )
        })?)?;
        Ok(Self {
            quit,
            owner,
            window_class: format!("GPUtwMcpTrayWindow{suffix}"),
        })
    }
}
```

4. 在 `fn user_key` 裡把 `tray::wide(` 換成 `wide(`（兩處）。

在 `tray/src/tray.rs`：刪除第 421-423 行的 `pub fn wide`，並在 import 區加入 `use crate::win::wide;`。

在 `tray/src/updates.rs` 第 1 行把 `use crate::tray::wide;` 換成 `use crate::win::wide;`。

把 `tray/src/main.rs` 換成：

```rust
#![windows_subsystem = "windows"]

use gputw_mcp::{session, tray, updates, win};
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    if let Err(error) = win::harden_dll_search() {
        eprintln!("GPUtw MCP: {error}");
        return ExitCode::FAILURE;
    }
    match env::args_os().nth(1).as_deref() {
        Some(arg) if arg == "--stdio" => match session::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("GPUtw MCP: {error}");
                ExitCode::FAILURE
            }
        },
        Some(arg) if arg == "--version" => {
            println!("GPUtw MCP for Windows {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some(arg) if arg == "--check-updates" => match updates::check() {
            Ok(report) => {
                println!("{}", report.to_json());
                if report.is_complete() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
            Err(error) => {
                eprintln!("GPUtw MCP: {error}");
                ExitCode::FAILURE
            }
        },
        None => {
            tray::show_usage();
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("Usage: gputw-mcp.exe --stdio | --version | --check-updates");
            ExitCode::FAILURE
        }
    }
}
```

- [ ] **Step 5: 格式化、測試、clippy**

```powershell
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all -- --check
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml
cargo +1.91.0 clippy --locked --manifest-path tray/Cargo.toml --all-targets -- -D warnings
```

Expected：`instance` 3 個測試與既有 5 個測試 PASS；clippy 無警告。若 clippy 指出 `session.rs` 有未使用的 import，依提示刪除。

- [ ] **Step 6: Commit**

```powershell
git add tray/Cargo.toml tray/src/lib.rs tray/src/win.rs tray/src/instance.rs tray/src/main.rs tray/src/session.rs tray/src/tray.rs tray/src/updates.rs
git commit -m "Split the launcher into a library and harden run-time DLL search" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 3: 介面語言模組與字串表

**Files:**
- Modify: `tray/Cargo.toml`（feature `Win32_Globalization`）
- Create: `tray/src/lang.rs`, `tray/src/text.rs`
- Modify: `tray/src/lib.rs`, `tray/src/tray.rs`

**Interfaces:**
- Consumes: 無。
- Produces:
  - `gputw_mcp::lang::Lang { TraditionalChinese, English }`、`ContentLang { Chinese, Japanese, English }`；`ui_lang_for(langid: u16) -> Lang`、`content_lang_for(langid: u16) -> ContentLang`、`ui_lang() -> Lang`、`content_lang() -> ContentLang`、`ContentLang::status_path(self) -> &'static str`（`/zh-TW/status`、`/ja/status`、`/en/status`；第 2 期使用）。
  - `gputw_mcp::text::Text`（每個欄位都是 `pub <name>: &'static str`）、`ZH`、`EN`、`for_lang(lang: Lang) -> &'static Text`、`t() -> &'static Text`、`fill(template: &str, values: &[(&str, &str)]) -> String`（把 `{name}` 換成值）、`Text::entries(&self) -> Vec<(&'static str, &'static str)>`。
  - 之後每個任務都以「在 `texts!` 巨集呼叫的最後加入這些行」的方式新增字串。每一行格式：`欄位名: "繁中", "English";`。兩種語言的 `{佔位符}` 必須相同（測試會檢查）。

- [ ] **Step 1: 寫測試**

建立 `tray/src/lang.rs`：

```rust
//! Picks the interface language from the Windows display language.

use std::sync::OnceLock;
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    TraditionalChinese,
    English,
}

/// Language for platform announcement text, which GPUtw publishes in three languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentLang {
    Chinese,
    Japanese,
    English,
}

/// zh-TW, zh-HK, zh-MO and the neutral zh-Hant.
const TRADITIONAL_CHINESE: [u16; 4] = [0x0404, 0x0C04, 0x1404, 0x7C04];
const PRIMARY_JAPANESE: u16 = 0x11;
const PRIMARY_MASK: u16 = 0x3ff;

pub fn ui_lang_for(langid: u16) -> Lang {
    if TRADITIONAL_CHINESE.contains(&langid) {
        Lang::TraditionalChinese
    } else {
        Lang::English
    }
}

pub fn content_lang_for(langid: u16) -> ContentLang {
    if TRADITIONAL_CHINESE.contains(&langid) {
        ContentLang::Chinese
    } else if langid & PRIMARY_MASK == PRIMARY_JAPANESE {
        ContentLang::Japanese
    } else {
        ContentLang::English
    }
}

fn langid() -> u16 {
    static LANGID: OnceLock<u16> = OnceLock::new();
    *LANGID.get_or_init(|| unsafe { GetUserDefaultUILanguage() })
}

pub fn ui_lang() -> Lang {
    ui_lang_for(langid())
}

pub fn content_lang() -> ContentLang {
    content_lang_for(langid())
}

impl ContentLang {
    pub fn status_path(self) -> &'static str {
        match self {
            ContentLang::Chinese => "/zh-TW/status",
            ContentLang::Japanese => "/ja/status",
            ContentLang::English => "/en/status",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traditional_chinese_locales_use_chinese() {
        for langid in [0x0404, 0x0C04, 0x1404, 0x7C04] {
            assert_eq!(ui_lang_for(langid), Lang::TraditionalChinese, "{langid:#06x}");
            assert_eq!(content_lang_for(langid), ContentLang::Chinese, "{langid:#06x}");
        }
    }

    #[test]
    fn other_locales_use_english_interface() {
        for langid in [0x0804, 0x1004, 0x0004, 0x0409, 0x0411, 0x0412] {
            assert_eq!(ui_lang_for(langid), Lang::English, "{langid:#06x}");
        }
    }

    #[test]
    fn announcements_follow_japanese_and_fall_back_to_english() {
        assert_eq!(content_lang_for(0x0411), ContentLang::Japanese);
        assert_eq!(content_lang_for(0x0804), ContentLang::English);
        assert_eq!(content_lang_for(0x0409), ContentLang::English);
        assert_eq!(ContentLang::Japanese.status_path(), "/ja/status");
    }
}
```

建立 `tray/src/text.rs`：

```rust
//! Every user-facing string, in Traditional Chinese and English.

use crate::lang::{self, Lang};

macro_rules! texts {
    ($($field:ident: $zh:expr, $en:expr;)*) => {
        /// User-facing strings for one interface language.
        pub struct Text {
            $(pub $field: &'static str,)*
        }

        /// Traditional Chinese strings.
        pub const ZH: Text = Text { $($field: $zh,)* };

        /// English strings.
        pub const EN: Text = Text { $($field: $en,)* };

        impl Text {
            /// Every field name with its text, for consistency checks.
            pub fn entries(&self) -> Vec<(&'static str, &'static str)> {
                vec![$((stringify!($field), self.$field),)*]
            }
        }
    };
}

texts! {
    tray_connected: "MCP 已連線", "MCP connected";
    tray_connecting: "MCP 連線中", "MCP connecting";
    menu_check_updates: "檢查官方更新", "Check upstream updates";
    menu_release_notes: "官方發行紀錄", "Upstream release notes";
    menu_exit: "關閉 GPUtw MCP", "Stop GPUtw MCP";
    update_check_failed: "無法檢查官方更新", "Could not check upstream updates";
    update_try_later: "請稍後再試。", "Try again later.";
    update_pins_unreadable: "無法讀取套件內的版本資料。", "Could not read the bundled version data.";
    update_available: "GPUtw 有官方更新", "GPUtw upstream update available";
    update_versions: "GPUtw 官方版本", "GPUtw upstream versions";
    update_repo_label: "官方專案", "Official project";
    update_mcp_label: "官方 MCP", "Official MCP";
    update_latest: "{label} {version}（最新版）", "{label} {version} (latest)";
    update_newer: "{label} {version}，上游 {latest}", "{label} {version}, upstream {latest}";
    update_unknown: "{label} {version}，無法查詢", "{label} {version}, could not check";
}

pub fn for_lang(lang: Lang) -> &'static Text {
    match lang {
        Lang::TraditionalChinese => &ZH,
        Lang::English => &EN,
    }
}

/// Strings for the current Windows display language.
pub fn t() -> &'static Text {
    for_lang(lang::ui_lang())
}

/// Replaces every `{name}` in `template` with its value.
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut text = template.to_owned();
    for (name, value) in values {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

#[cfg(test)]
fn placeholders(template: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else {
            break;
        };
        names.push(&after[..end]);
        rest = &after[end + 1..];
    }
    names.sort_unstable();
    names.dedup();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_languages_define_every_text_with_the_same_placeholders() {
        let zh = ZH.entries();
        let en = EN.entries();
        assert_eq!(zh.len(), en.len());
        for ((name, chinese), (other, english)) in zh.into_iter().zip(en) {
            assert_eq!(name, other);
            assert!(!chinese.is_empty() && !english.is_empty(), "{name}");
            assert_eq!(placeholders(chinese), placeholders(english), "{name}");
        }
    }

    #[test]
    fn fill_replaces_every_named_value() {
        assert_eq!(
            fill("金鑰「{name}」剩 {days} 天，{name}", &[("name", "school"), ("days", "3")]),
            "金鑰「school」剩 3 天，school"
        );
    }

    #[test]
    fn language_selects_the_table() {
        assert_eq!(for_lang(Lang::English).tray_connected, "MCP connected");
        assert_eq!(for_lang(Lang::TraditionalChinese).tray_connected, "MCP 已連線");
    }
}
```

在 `tray/src/lib.rs` 加入 `pub mod lang;` 與 `pub mod text;`（依字母順序）。在 `tray/Cargo.toml` 的 feature 清單加入 `"Win32_Globalization"`。

- [ ] **Step 2: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml lang text`
Expected: 6 個測試 PASS（這兩個模組是純邏輯，沒有先失敗的實作步驟；若有失敗，修正字串表直到通過）。

- [ ] **Step 3: 通知區改用字串表**

在 `tray/src/tray.rs` 加入 `use crate::text::{fill, t};`，並做以下替換：

`fn label` 換成：

```rust
    fn label(&self) -> &'static str {
        if self.ready.get() {
            t().tray_connected
        } else {
            t().tray_connecting
        }
    }
```

`begin_check` 最後的 `show_update_notice(window, "無法檢查官方更新", "請稍後再試。");` 換成：

```rust
            show_update_notice(window, t().update_check_failed, t().update_try_later);
```

`finish_check` 的 `match report { … }` 整段換成：

```rust
        let text = t();
        match report {
            Ok(report) => {
                let mut notified = false;
                if manual || cache.newly_available(&report) {
                    let title =
                        if report.repo.available().is_some() || report.mcp.available().is_some() {
                            text.update_available
                        } else {
                            text.update_versions
                        };
                    let repo = source_message(text.update_repo_label, "v", &report.repo);
                    let mcp = source_message(text.update_mcp_label, "", &report.mcp);
                    notified = show_update_notice(window, title, &format!("{repo}\n{mcp}"));
                }
                cache.record(notified.then_some(&report));
            }
            Err(_) => {
                if manual {
                    show_update_notice(window, text.update_check_failed, text.update_pins_unreadable);
                }
                cache.record(None);
            }
        }
```

`fn menu` 裡的三個 `AppendMenuW(… wide("…") …)` 換成：

```rust
            let text = t();
            AppendMenuW(menu, MF_STRING, CHECK_UPDATES, wide(text.menu_check_updates).as_ptr());
            AppendMenuW(menu, MF_STRING, RELEASE_NOTES, wide(text.menu_release_notes).as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(menu, MF_STRING, EXIT, wide(text.menu_exit).as_ptr());
```

（保留前面的狀態行與第一條分隔線。）

`fn source_message` 換成：

```rust
fn source_message(label: &str, prefix: &str, source: &Source) -> String {
    let text = t();
    let version = format!("{prefix}{}", source.current);
    match &source.latest {
        Ok(latest) if *latest == source.current => {
            fill(text.update_latest, &[("label", label), ("version", &version)])
        }
        Ok(latest) => fill(
            text.update_newer,
            &[
                ("label", label),
                ("version", &version),
                ("latest", &format!("{prefix}{latest}")),
            ],
        ),
        Err(_) => fill(text.update_unknown, &[("label", label), ("version", &version)]),
    }
}
```

`show_usage` 維持原樣（Task 19 會移除）。

- [ ] **Step 4: 檢查**

Run：三個 Global Constraints 檢查指令（先執行一次 `cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all`）。Expected：全部通過。

- [ ] **Step 5: Commit**

```powershell
git add tray/Cargo.toml tray/src/lib.rs tray/src/lang.rs tray/src/text.rs tray/src/tray.rs
git commit -m "Pick the interface language from Windows and centralize strings" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 4: 兩個執行檔、manifest、參數防護

**Files:**
- Modify: `tray/Cargo.toml`, `tray/build.rs`, `tray/windows.rc`, `tray/src/lib.rs`, `tray/src/main.rs`, `tray/src/win.rs`, `tray/src/text.rs`
- Create: `tray/gputw-mcp.manifest`, `tray/src/args.rs`, `tray/src/cli/mod.rs`, `tray/src/bin/gputw-mcp-cli.rs`

**Interfaces:**
- Consumes: `win::harden_dll_search`、`text::t`。
- Produces:
  - `gputw_mcp::args::contains_secret(args: &[OsString]) -> bool`。
  - `gputw_mcp::win::message_box(owner: HWND, title: &str, text: &str, style: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT`。
  - `gputw_mcp::cli::main(args: Vec<OsString>) -> u8`（Task 17 會整個改寫 `cli/mod.rs`，但保留這個簽章）。
  - 新字串：`secret_argument`、`use_cli`、`cli_no_stdio`、`gui_usage`、`cli_usage`。

- [ ] **Step 1: 寫測試**

建立 `tray/src/args.rs`：

```rust
//! Command-line checks shared by both executables.

use std::ffi::OsString;

const KEY_PREFIX: &str = "gputw_live_";

/// API keys must never arrive on the command line, where other processes can read them.
pub fn contains_secret(args: &[OsString]) -> bool {
    let _ = KEY_PREFIX;
    args.is_empty() && !args.is_empty()
}

#[cfg(test)]
mod tests {
    use super::contains_secret;
    use std::ffi::OsString;

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn key_like_arguments_are_detected_anywhere() {
        assert!(contains_secret(&args(&["key", "add", "gputw_live_abc"])));
        assert!(contains_secret(&args(&["--key=GPUTW_LIVE_abc"])));
        assert!(contains_secret(&args(&["prefix-gputw_live_abc"])));
    }

    #[test]
    fn ordinary_arguments_pass() {
        assert!(!contains_secret(&args(&["--stdio", "--key", "school"])));
        assert!(!contains_secret(&args(&[])));
    }
}
```

在 `tray/src/lib.rs` 加入 `pub mod args;`。

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml args`
Expected: `key_like_arguments_are_detected_anywhere` FAIL。

- [ ] **Step 3: 實作**

把 `contains_secret` 換成：

```rust
pub fn contains_secret(args: &[OsString]) -> bool {
    args.iter()
        .any(|arg| arg.to_string_lossy().to_ascii_lowercase().contains(KEY_PREFIX))
}
```

在 `tray/src/text.rs` 的 `texts!` 呼叫最後加入：

```rust
    secret_argument: "金鑰不能放在命令列參數。請改用 gputw-mcp-cli key add <名稱>，或在「GPUtw MCP 管理」新增金鑰。", "Do not pass an API key as a command-line argument. Use gputw-mcp-cli key add <name>, or add the key in GPUtw MCP Manager.";
    use_cli: "金鑰與 Skill 指令請改用同一個資料夾裡的 gputw-mcp-cli.exe，例如：\ngputw-mcp-cli key list", "Run key and skill commands with gputw-mcp-cli.exe from the same folder, for example:\ngputw-mcp-cli key list";
    cli_no_stdio: "gputw-mcp-cli.exe 不提供 MCP 連線。請在 MCP 用戶端把命令設為 gputw-mcp.exe，參數為 --stdio。", "gputw-mcp-cli.exe does not serve MCP. Set the MCP client command to gputw-mcp.exe with the --stdio argument.";
    gui_usage: "用法：gputw-mcp.exe --stdio [--key <名稱>] | --keys | --version | --check-updates", "Usage: gputw-mcp.exe --stdio [--key <name>] | --keys | --version | --check-updates";
    cli_usage: "用法：gputw-mcp-cli [--json] <指令>\n\n  key list [--check]\n  key add <名稱> [--expires <yyyy-mm-dd>|never] [--default] [--stdin] [--no-check]\n  key rotate <名稱> [--expires <yyyy-mm-dd>|never] [--default] [--stdin] [--no-check]\n  key rename <舊名稱> <新名稱>\n  key remove <名稱> [--yes]\n  key default [<名稱>|--clear]\n  key check [<名稱>|--all]\n  key expires <名稱> <yyyy-mm-dd>|never\n  key command [<名稱>] [--client codex|json]\n  key resolve [--key <名稱>]\n  key import-env [--name <名稱>] [--remove-env] [--no-check]\n  connections\n  --version", "Usage: gputw-mcp-cli [--json] <command>\n\n  key list [--check]\n  key add <name> [--expires <yyyy-mm-dd>|never] [--default] [--stdin] [--no-check]\n  key rotate <name> [--expires <yyyy-mm-dd>|never] [--default] [--stdin] [--no-check]\n  key rename <old-name> <new-name>\n  key remove <name> [--yes]\n  key default [<name>|--clear]\n  key check [<name>|--all]\n  key expires <name> <yyyy-mm-dd>|never\n  key command [<name>] [--client codex|json]\n  key resolve [--key <name>]\n  key import-env [--name <name>] [--remove-env] [--no-check]\n  connections\n  --version";
```

在 `tray/src/win.rs` 加入 import 與函式：

```rust
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MESSAGEBOX_RESULT, MESSAGEBOX_STYLE};

pub fn message_box(owner: HWND, title: &str, text: &str, style: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    unsafe { MessageBoxW(owner, wide(text).as_ptr(), wide(title).as_ptr(), style) }
}
```

（`HWND` 併入既有的 `windows_sys::Win32::Foundation::{…}` import。）

建立 `tray/src/cli/mod.rs`（最小版，Task 17 會擴充）：

```rust
//! `gputw-mcp-cli.exe`: console commands for keys and connections.

use crate::args;
use crate::text::t;
use std::ffi::OsString;
use std::io::{self, Write};

pub fn main(args: Vec<OsString>) -> u8 {
    let mut out = io::stdout().lock();
    let mut err = io::stderr().lock();
    run(&args, &mut out, &mut err)
}

fn run(args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    if args::contains_secret(args) {
        let _ = writeln!(err, "gputw-mcp-cli: {}", t().secret_argument);
        return 2;
    }
    match args.first().and_then(|arg| arg.to_str()) {
        Some("--stdio") => {
            let _ = writeln!(err, "gputw-mcp-cli: {}", t().cli_no_stdio);
            2
        }
        Some("--version") => {
            let _ = writeln!(out, "GPUtw MCP CLI for Windows {}", env!("CARGO_PKG_VERSION"));
            0
        }
        _ => {
            let _ = writeln!(err, "{}", t().cli_usage);
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::run;
    use std::ffi::OsString;

    fn call(values: &[&str]) -> (u8, String, String) {
        let args: Vec<OsString> = values.iter().map(OsString::from).collect();
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = run(&args, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn secret_arguments_are_refused_without_echo() {
        let (code, out, err) = call(&["key", "add", "x", "gputw_live_secret123"]);
        assert_eq!(code, 2);
        assert!(!out.contains("secret123") && !err.contains("secret123"));
    }

    #[test]
    fn stdio_is_refused() {
        assert_eq!(call(&["--stdio"]).0, 2);
    }

    #[test]
    fn version_succeeds() {
        assert_eq!(call(&["--version"]).0, 0);
    }
}
```

建立 `tray/src/bin/gputw-mcp-cli.rs`：

```rust
use gputw_mcp::{cli, win};
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    if let Err(error) = win::harden_dll_search() {
        eprintln!("gputw-mcp-cli: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::from(cli::main(env::args_os().skip(1).collect()))
}
```

在 `tray/src/lib.rs` 加入 `pub mod cli;`。在 `tray/Cargo.toml` 的 `[[bin]] gputw-mcp` 後面加入：

```toml
[[bin]]
name = "gputw-mcp-cli"
path = "src/bin/gputw-mcp-cli.rs"
```

把 `tray/src/main.rs` 換成：

```rust
#![windows_subsystem = "windows"]

use gputw_mcp::text::t;
use gputw_mcp::{args, session, tray, updates, win};
use std::env;
use std::ffi::OsString;
use std::process::ExitCode;
use std::ptr::null_mut;
use windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONINFORMATION;

fn main() -> ExitCode {
    if let Err(error) = win::harden_dll_search() {
        eprintln!("GPUtw MCP: {error}");
        return ExitCode::FAILURE;
    }
    let arguments: Vec<OsString> = env::args_os().skip(1).collect();
    if args::contains_secret(&arguments) {
        eprintln!("GPUtw MCP: {}", t().secret_argument);
        return ExitCode::from(2);
    }
    match arguments.first().and_then(|argument| argument.to_str()) {
        Some("--stdio") => match session::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("GPUtw MCP: {error}");
                ExitCode::FAILURE
            }
        },
        Some("--version") => {
            println!("GPUtw MCP for Windows {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("--check-updates") => match updates::check() {
            Ok(report) => {
                println!("{}", report.to_json());
                if report.is_complete() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
            Err(error) => {
                eprintln!("GPUtw MCP: {error}");
                ExitCode::FAILURE
            }
        },
        Some("key" | "skill") => {
            win::message_box(null_mut(), "GPUtw MCP", t().use_cli, MB_ICONINFORMATION);
            ExitCode::from(2)
        }
        None => {
            tray::show_usage();
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{}", t().gui_usage);
            ExitCode::FAILURE
        }
    }
}
```

- [ ] **Step 4: 加入 manifest**

建立 `tray/gputw-mcp.manifest`：

```xml
<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0"
        processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
```

把 `tray/windows.rc` 換成：

```text
1 24 "gputw-mcp.manifest"
101 ICON "../assets/gputw-mcp.ico"
102 ICON "../assets/tray-starting.ico"
103 ICON "../assets/tray-connected.ico"
```

把 `tray/build.rs` 換成：

```rust
fn main() {
    for path in [
        "windows.rc",
        "gputw-mcp.manifest",
        "../assets/gputw-mcp.ico",
        "../assets/tray-starting.ico",
        "../assets/tray-connected.ico",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    // Resolve imported DLLs such as winhttp.dll from System32 only, never from the package folder.
    println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    // windows.rc embeds the application manifest; keep the linker from adding a second one.
    println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
    embed_resource::compile("windows.rc", embed_resource::NONE)
        .manifest_required()
        .expect("compile Windows icon resources");
}
```

`embed_resource::compile` 對所有 bin 連結資源，所以兩個執行檔都會有圖示與 manifest；CLI 的金鑰輸入框（Task 16）也因此能用 Common Controls 6。

- [ ] **Step 5: 跑測試、確認兩個執行檔與 manifest**

```powershell
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml
cargo +1.91.0 build --locked --manifest-path tray/Cargo.toml
foreach ($exe in 'gputw-mcp.exe', 'gputw-mcp-cli.exe') {
    $bytes = [IO.File]::ReadAllText((Resolve-Path "tray/target/debug/$exe"), [Text.Encoding]::ASCII)
    "$exe manifest: $($bytes.Contains('PerMonitorV2') -and $bytes.Contains('Microsoft.Windows.Common-Controls'))"
}
& tray/target/debug/gputw-mcp-cli.exe --stdio; "exit $LASTEXITCODE"
& tray/target/debug/gputw-mcp-cli.exe --version; "exit $LASTEXITCODE"
```

Expected：所有測試 PASS；兩行 `manifest: True`；`--stdio` 印出繁中或英文的拒絕訊息並 `exit 2`；`--version` 印出 `GPUtw MCP CLI for Windows 0.3.0` 並 `exit 0`。若連結時出現 `CVT1100: duplicate resource`，確認 `build.rs` 有 `/MANIFEST:NO`。

- [ ] **Step 6: clippy 與 commit**

Run：`cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all -- --check` 與 `cargo +1.91.0 clippy --locked --manifest-path tray/Cargo.toml --all-targets -- -D warnings`。Expected：通過。

```powershell
git add tray/Cargo.toml tray/build.rs tray/windows.rc tray/gputw-mcp.manifest tray/src/lib.rs tray/src/main.rs tray/src/win.rs tray/src/text.rs tray/src/args.rs tray/src/cli/mod.rs tray/src/bin/gputw-mcp-cli.rs
git commit -m "Add gputw-mcp-cli.exe, an application manifest and key argument guards" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 5: 本機資料夾與日期、時鐘

**Files:**
- Modify: `tray/Cargo.toml`（feature `Win32_System_SystemInformation`）, `tray/src/lib.rs`
- Create: `tray/src/data.rs`, `tray/src/clock.rs`

**Interfaces:**
- Consumes: `instance::current`。
- Produces:
  - `gputw_mcp::data::DataDir`（`Clone`, `Debug`）：`at(root: PathBuf) -> DataDir`、`for_instance(local_app_data: &Path, instance: Option<&str>) -> DataDir`、`user() -> io::Result<DataDir>`、`root(&self) -> &Path`、`read_json(&self, file: &str) -> Option<Value>`（上限 1 MiB，缺檔或格式錯誤為 `None`）、`write_json(&self, file: &str, value: &Value) -> io::Result<()>`（暫存檔 `<file>.<pid>.tmp` 再改名）。
  - 測試專用（`#[cfg(test)]`）：`data::TestDir`（`create() -> TestDir`、欄位 `pub dir: DataDir`，`Drop` 時刪除資料夾）。
  - `gputw_mcp::clock::Date`（`Copy`, `Ord`, `Hash`, `Display` 為 `yyyy-mm-dd`）：`Date::EPOCH`、`new(year: i32, month: u32, day: u32) -> Option<Date>`、`parse(text: &str) -> Option<Date>`、`year(self) -> i32`、`month(self) -> u32`、`day(self) -> u32`、`days_from_epoch(self) -> i64`、`from_days(days: i64) -> Date`、`days_until(self, later: Date) -> i64`。
  - `gputw_mcp::clock::Clock` trait：`now(&self) -> u64`（Unix 秒）、`today(&self) -> Date`（本地日期）、`utc_offset(&self) -> i64`（秒）。`SystemClock` 實作它。
  - `clock::format_local(unix: u64, offset: i64) -> String`（`yyyy-mm-dd HH:MM`）、`clock::filetime_to_unix(filetime: u64) -> u64`。
  - 測試專用：`clock::FixedClock`（`at(today: Date) -> FixedClock`，欄位 `pub now: Cell<u64>`、`pub today: Cell<Date>`）。

- [ ] **Step 1: 寫測試**

建立 `tray/src/clock.rs`，先放型別、空實作與測試：

```rust
//! Calendar dates and the clock, behind a trait so expiry logic can be tested.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};
use windows_sys::Win32::Foundation::SYSTEMTIME;
use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};

const SECONDS_PER_DAY: i64 = 86_400;
const FILETIME_UNIX_EPOCH: u64 = 116_444_736_000_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u32,
    day: u32,
}

impl Date {
    pub const EPOCH: Date = Date {
        year: 1970,
        month: 1,
        day: 1,
    };

    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        let _ = (year, month, day);
        None
    }

    pub fn parse(text: &str) -> Option<Self> {
        let _ = text;
        None
    }

    pub fn year(self) -> i32 {
        self.year
    }

    pub fn month(self) -> u32 {
        self.month
    }

    pub fn day(self) -> u32 {
        self.day
    }

    pub fn days_from_epoch(self) -> i64 {
        0
    }

    pub fn from_days(days: i64) -> Self {
        let _ = days;
        Self::EPOCH
    }

    pub fn days_until(self, later: Date) -> i64 {
        later.days_from_epoch() - self.days_from_epoch()
    }
}

impl fmt::Display for Date {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

pub trait Clock {
    /// Seconds since the Unix epoch.
    fn now(&self) -> u64;
    /// Today's date in the user's time zone.
    fn today(&self) -> Date;
    /// Local time minus UTC, in seconds.
    fn utc_offset(&self) -> i64;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }

    fn today(&self) -> Date {
        let local = local_time();
        Date::new(
            i32::from(local.wYear),
            u32::from(local.wMonth),
            u32::from(local.wDay),
        )
        .unwrap_or(Date::EPOCH)
    }

    fn utc_offset(&self) -> i64 {
        let difference = seconds(&local_time()) - seconds(&utc_time());
        (difference + 30).div_euclid(60) * 60
    }
}

fn local_time() -> SYSTEMTIME {
    let mut time = SYSTEMTIME::default();
    unsafe { GetLocalTime(&mut time) };
    time
}

fn utc_time() -> SYSTEMTIME {
    let mut time = SYSTEMTIME::default();
    unsafe { GetSystemTime(&mut time) };
    time
}

fn seconds(time: &SYSTEMTIME) -> i64 {
    let days = Date::new(
        i32::from(time.wYear),
        u32::from(time.wMonth),
        u32::from(time.wDay),
    )
    .map_or(0, Date::days_from_epoch);
    days * SECONDS_PER_DAY
        + i64::from(time.wHour) * 3_600
        + i64::from(time.wMinute) * 60
        + i64::from(time.wSecond)
}

/// `yyyy-mm-dd HH:MM` in local time.
pub fn format_local(unix: u64, offset: i64) -> String {
    let _ = (unix, offset);
    String::new()
}

/// Converts a FILETIME count of 100 ns intervals since 1601 to Unix seconds.
pub fn filetime_to_unix(filetime: u64) -> u64 {
    filetime.saturating_sub(FILETIME_UNIX_EPOCH) / 10_000_000
}

#[cfg(test)]
pub struct FixedClock {
    pub now: std::cell::Cell<u64>,
    pub today: std::cell::Cell<Date>,
}

#[cfg(test)]
impl FixedClock {
    pub fn at(today: Date) -> Self {
        Self {
            now: std::cell::Cell::new(today.days_from_epoch() as u64 * 86_400 + 43_200),
            today: std::cell::Cell::new(today),
        }
    }
}

#[cfg(test)]
impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.now.get()
    }

    fn today(&self) -> Date {
        self.today.get()
    }

    fn utc_offset(&self) -> i64 {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_parse_strictly() {
        assert_eq!(Date::parse("2027-01-31").unwrap().to_string(), "2027-01-31");
        assert!(Date::parse("2028-02-29").is_some());
        for text in ["2026-02-29", "2026-13-01", "2026-1-01", "2026-01-1", "26-01-01", "2026/01/01", "abcd-01-01", ""] {
            assert!(Date::parse(text).is_none(), "{text}");
        }
    }

    #[test]
    fn day_numbers_round_trip() {
        assert_eq!(Date::EPOCH.days_from_epoch(), 0);
        assert_eq!(Date::new(2000, 3, 1).unwrap().days_from_epoch(), 11_017);
        for days in (-1_000..40_000).step_by(37) {
            assert_eq!(Date::from_days(days).days_from_epoch(), days);
        }
    }

    #[test]
    fn days_until_counts_calendar_days() {
        let today = Date::new(2026, 12, 8).unwrap();
        assert_eq!(today.days_until(Date::new(2026, 12, 22).unwrap()), 14);
        assert_eq!(today.days_until(Date::new(2026, 12, 7).unwrap()), -1);
    }

    #[test]
    fn local_time_formatting_applies_the_offset() {
        assert_eq!(format_local(0, 8 * 3_600), "1970-01-01 08:00");
        assert_eq!(format_local(0, -3_600), "1969-12-31 23:00");
        assert_eq!(filetime_to_unix(FILETIME_UNIX_EPOCH + 10_000_000), 1);
    }
}
```

建立 `tray/src/data.rs`：

```rust
//! Files under `%LOCALAPPDATA%\GPUtw-MCP`, replaced through a temporary file.

use crate::instance;
use serde_json::Value;
use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

const MAX_FILE: u64 = 1_048_576;

#[derive(Clone, Debug)]
pub struct DataDir {
    root: PathBuf,
}

impl DataDir {
    pub fn at(root: PathBuf) -> Self {
        Self { root }
    }

    /// Test groups get their own subfolder and never touch the interactive user's files.
    pub fn for_instance(local_app_data: &Path, instance: Option<&str>) -> Self {
        let root = local_app_data.join("GPUtw-MCP");
        Self::at(match instance {
            Some(name) => root.join(name),
            None => root,
        })
    }

    pub fn user() -> io::Result<Self> {
        let base = env::var_os("LOCALAPPDATA")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "LOCALAPPDATA is not set"))?;
        Ok(Self::for_instance(&base, instance::current()?.as_deref()))
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn read_json(&self, file: &str) -> Option<Value> {
        let _ = (file, MAX_FILE);
        None
    }

    pub fn write_json(&self, file: &str, value: &Value) -> io::Result<()> {
        let _ = (file, value);
        Err(io::Error::other("not implemented"))
    }
}

#[cfg(test)]
pub struct TestDir {
    pub dir: DataDir,
}

#[cfg(test)]
impl TestDir {
    pub fn create() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let name = format!(
            "gputw-mcp-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        Self {
            dir: DataDir::at(env::temp_dir().join(name)),
        }
    }
}

#[cfg(test)]
impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.dir.root());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn instance_data_lives_in_a_subfolder() {
        let base = Path::new(r"C:\Users\me\AppData\Local");
        assert_eq!(
            DataDir::for_instance(base, None).root(),
            Path::new(r"C:\Users\me\AppData\Local\GPUtw-MCP")
        );
        assert_eq!(
            DataDir::for_instance(base, Some("test-1")).root(),
            Path::new(r"C:\Users\me\AppData\Local\GPUtw-MCP\test-1")
        );
    }

    #[test]
    fn json_round_trips_without_leaving_temporary_files() {
        let test = TestDir::create();
        test.dir.write_json("keys.json", &json!({"a": 1})).unwrap();
        test.dir.write_json("keys.json", &json!({"a": 2})).unwrap();
        assert_eq!(test.dir.read_json("keys.json"), Some(json!({"a": 2})));
        let names: Vec<String> = fs::read_dir(test.dir.root())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["keys.json"]);
    }

    #[test]
    fn missing_invalid_or_oversized_files_read_as_none() {
        let test = TestDir::create();
        assert_eq!(test.dir.read_json("keys.json"), None);
        fs::create_dir_all(test.dir.root()).unwrap();
        fs::write(test.dir.root().join("bad.json"), "{").unwrap();
        assert_eq!(test.dir.read_json("bad.json"), None);
        let large = format!("\"{}\"", "a".repeat(MAX_FILE as usize));
        fs::write(test.dir.root().join("large.json"), large).unwrap();
        assert_eq!(test.dir.read_json("large.json"), None);
    }
}
```

在 `tray/src/lib.rs` 加入 `pub mod clock;`、`pub mod data;`。在 `tray/Cargo.toml` feature 清單加入 `"Win32_System_SystemInformation"`。

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml clock data`
Expected: `dates_parse_strictly`、`day_numbers_round_trip`、`json_round_trips_without_leaving_temporary_files` 等 FAIL。

- [ ] **Step 3: 實作**

在 `tray/src/clock.rs` 把 `Date::new`、`Date::parse`、`days_from_epoch`、`from_days`、`format_local` 換成以下實作，並加入三個私有函式：

```rust
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        let valid = (1..=9999).contains(&year)
            && (1..=12).contains(&month)
            && (1..=days_in_month(year, month)).contains(&day);
        valid.then_some(Self { year, month, day })
    }

    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return None;
        }
        let year = i32::try_from(number(&text[0..4])?).ok()?;
        Self::new(year, number(&text[5..7])?, number(&text[8..10])?)
    }
```

```rust
    pub fn days_from_epoch(self) -> i64 {
        days_from_civil(
            i64::from(self.year),
            i64::from(self.month),
            i64::from(self.day),
        )
    }

    pub fn from_days(days: i64) -> Self {
        let (year, month, day) = civil_from_days(days);
        Self {
            year: year as i32,
            month: month as u32,
            day: day as u32,
        }
    }
```

```rust
pub fn format_local(unix: u64, offset: i64) -> String {
    let local = unix as i64 + offset;
    let date = Date::from_days(local.div_euclid(SECONDS_PER_DAY));
    let seconds = local.rem_euclid(SECONDS_PER_DAY);
    format!("{date} {:02}:{:02}", seconds / 3_600, seconds % 3_600 / 60)
}

fn number(text: &str) -> Option<u32> {
    if text.bytes().all(|byte| byte.is_ascii_digit()) {
        text.parse().ok()
    } else {
        None
    }
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    }
}

/// Howard Hinnant's days-from-civil algorithm, counting from 1970-01-01.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let shifted_month = (month + 9) % 12;
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    (year_of_era + era * 400 + i64::from(month <= 2), month, day)
}
```

在 `tray/src/data.rs` 把 `read_json`、`write_json` 換成：

```rust
    pub fn read_json(&self, file: &str) -> Option<Value> {
        let mut bytes = Vec::new();
        fs::File::open(self.root.join(file))
            .ok()?
            .take(MAX_FILE + 1)
            .read_to_end(&mut bytes)
            .ok()?;
        if bytes.len() as u64 > MAX_FILE {
            return None;
        }
        serde_json::from_slice(&bytes).ok()
    }

    pub fn write_json(&self, file: &str, value: &Value) -> io::Result<()> {
        fs::create_dir_all(&self.root)?;
        let temporary = self
            .root
            .join(format!("{file}.{}.tmp", std::process::id()));
        fs::write(&temporary, value.to_string())?;
        fs::rename(&temporary, self.root.join(file)).inspect_err(|_| {
            let _ = fs::remove_file(&temporary);
        })
    }
```

- [ ] **Step 4: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml clock data`
Expected: 7 個測試 PASS。

- [ ] **Step 5: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先 `cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all`）。

```powershell
git add tray/Cargo.toml tray/src/lib.rs tray/src/clock.rs tray/src/data.rs
git commit -m "Add the local data folder and calendar dates" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 6: 金鑰名稱與記憶體中的金鑰

**Files:**
- Modify: `tray/src/lib.rs`
- Create: `tray/src/keys/mod.rs`, `tray/src/keys/name.rs`, `tray/src/keys/secret.rs`

**Interfaces:**
- Consumes: 無。
- Produces:
  - `gputw_mcp::keys::name::KeyName`（`Clone`, `Debug`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`, `Display`）：`parse(text: &str) -> Option<KeyName>`、`as_str(&self) -> &str`。
  - `gputw_mcp::keys::secret::Secret`（不實作 `Clone`；`Debug` 只顯示結尾；`Drop` 清零）：`new(value: String) -> Option<Secret>`（非空且不含 NUL）、`from_input(raw: &str) -> Option<Secret>`（先 `clean_pasted`，再要求 1-512 個可見 ASCII 字元）、`from_env(value: OsString) -> Option<Secret>`、`expose(&self) -> &str`、`tail(&self) -> String`（最後 4 字元）、`char_count(&self) -> usize`、`summary(&self) -> String`（如 `gputw_live_…a1b2`）。
  - `secret::clean_pasted(raw: &str) -> String`、`secret::zero_bytes(buffer: &mut [u8])`、`secret::zero_wide(buffer: &mut [u16])`。

- [ ] **Step 1: 寫測試**

建立 `tray/src/keys/mod.rs`：

```rust
//! Named GPUtw API keys.

pub mod name;
pub mod secret;
```

在 `tray/src/lib.rs` 加入 `pub mod keys;`。

建立 `tray/src/keys/name.rs`：

```rust
//! Key names: `^[a-z0-9][a-z0-9_-]{0,31}$`.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KeyName(String);

impl KeyName {
    pub fn parse(text: &str) -> Option<Self> {
        let _ = text;
        None
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for KeyName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::KeyName;

    #[test]
    fn valid_names() {
        for name in ["school", "a", "0", "lab-2", "my_key", &"a".repeat(32)] {
            assert_eq!(KeyName::parse(name).unwrap().as_str(), name);
        }
    }

    #[test]
    fn invalid_names() {
        for name in ["", "-a", "_a", "School", "a b", "a.b", "金鑰", &"a".repeat(33)] {
            assert!(KeyName::parse(name).is_none(), "{name}");
        }
    }
}
```

建立 `tray/src/keys/secret.rs`：

```rust
//! An API key in memory: zeroed on drop and shown only by its last four characters.

use std::ffi::OsString;
use std::fmt;
use std::ptr;
use std::sync::atomic::{compiler_fence, Ordering};

const MAX_CHARS: usize = 512;

pub struct Secret(String);

impl Secret {
    pub fn new(value: String) -> Option<Self> {
        let secret = Self(value);
        (!secret.0.is_empty() && !secret.0.contains('\0')).then_some(secret)
    }

    pub fn from_input(raw: &str) -> Option<Self> {
        let _ = (raw, MAX_CHARS);
        None
    }

    pub fn from_env(value: OsString) -> Option<Self> {
        Self::new(value.into_string().ok()?)
    }

    pub fn expose(&self) -> &str {
        &self.0
    }

    pub fn tail(&self) -> String {
        String::new()
    }

    pub fn char_count(&self) -> usize {
        self.0.chars().count()
    }

    pub fn summary(&self) -> String {
        String::new()
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        zero_bytes(unsafe { self.0.as_mut_vec() });
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Secret(…{})", self.tail())
    }
}

pub fn zero_bytes(buffer: &mut [u8]) {
    for byte in buffer.iter_mut() {
        unsafe { ptr::write_volatile(byte, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

pub fn zero_wide(buffer: &mut [u16]) {
    for unit in buffer.iter_mut() {
        unsafe { ptr::write_volatile(unit, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

/// Removes what people paste around a key: quotes, `GPUTW_API_KEY=`, `Bearer ` and spaces.
pub fn clean_pasted(raw: &str) -> String {
    let _ = raw;
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasted_text_is_cleaned() {
        for raw in [
            "gputw_live_abc123",
            "  gputw_live_abc123\r\n",
            "\"gputw_live_abc123\"",
            "'gputw_live_abc123'",
            "GPUTW_API_KEY=gputw_live_abc123",
            "gputw_api_key=\"gputw_live_abc123\"",
            "Bearer gputw_live_abc123",
            "bearer 'gputw_live_abc123'",
            "gputw_live_ abc123",
        ] {
            assert_eq!(clean_pasted(raw), "gputw_live_abc123", "{raw:?}");
        }
    }

    #[test]
    fn input_must_be_visible_ascii() {
        assert!(Secret::from_input("").is_none());
        assert!(Secret::from_input("   ").is_none());
        assert!(Secret::from_input("gputw_live_金鑰").is_none());
        assert!(Secret::from_input(&"a".repeat(513)).is_none());
        assert!(Secret::from_input("gputw_live_ok").is_some());
    }

    #[test]
    fn only_the_tail_is_shown() {
        let secret = Secret::from_input("gputw_live_abcdefgh1234").unwrap();
        assert_eq!(secret.tail(), "1234");
        assert_eq!(secret.summary(), "gputw_live_…1234");
        assert_eq!(secret.char_count(), 23);
        assert_eq!(format!("{secret:?}"), "Secret(…1234)");
        let other = Secret::from_input("abc").unwrap();
        assert_eq!(other.tail(), "abc");
        assert_eq!(other.summary(), "…abc");
        let unusual = Secret::from_input("gputw_live_ab_cd_9999").unwrap();
        assert_eq!(unusual.summary(), "gputw_live_…9999");
    }

    #[test]
    fn zeroing_clears_buffers() {
        let mut bytes = *b"secret";
        zero_bytes(&mut bytes);
        assert_eq!(bytes, [0; 6]);
        let mut units = [1u16, 2, 3];
        zero_wide(&mut units);
        assert_eq!(units, [0; 3]);
    }
}
```

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml keys::`
Expected: `valid_names`、`pasted_text_is_cleaned`、`input_must_be_visible_ascii`、`only_the_tail_is_shown` FAIL。

- [ ] **Step 3: 實作**

在 `tray/src/keys/name.rs` 把 `parse` 換成：

```rust
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        let first = *bytes.first()?;
        let valid = bytes.len() <= 32
            && (first.is_ascii_lowercase() || first.is_ascii_digit())
            && bytes[1..].iter().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-')
            });
        valid.then(|| Self(text.to_owned()))
    }
```

在 `tray/src/keys/secret.rs` 把 `from_input`、`tail`、`summary`、`clean_pasted` 換成以下實作，並加入三個私有函式：

```rust
    pub fn from_input(raw: &str) -> Option<Self> {
        let secret = Self::new(clean_pasted(raw))?;
        (secret.0.len() <= MAX_CHARS && secret.0.bytes().all(|byte| byte.is_ascii_graphic()))
            .then_some(secret)
    }
```

```rust
    pub fn tail(&self) -> String {
        let count = self.char_count();
        self.0.chars().skip(count.saturating_sub(4)).collect()
    }
```

```rust
    pub fn summary(&self) -> String {
        format!("{}…{}", visible_prefix(&self.0), self.tail())
    }
```

```rust
pub fn clean_pasted(raw: &str) -> String {
    let mut text = strip_quotes(raw);
    if let Some(rest) = strip_prefix_ignore_case(text, "GPUTW_API_KEY=") {
        text = strip_quotes(rest);
    }
    if let Some(rest) = strip_prefix_ignore_case(text, "Bearer ") {
        text = strip_quotes(rest);
    }
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn strip_quotes(text: &str) -> &str {
    let text = text.trim();
    for quote in ['"', '\'', '`'] {
        if text.len() >= 2 && text.starts_with(quote) && text.ends_with(quote) {
            return text[1..text.len() - 1].trim();
        }
    }
    text
}

fn strip_prefix_ignore_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

/// `gputw_<kind>_` when the key has that shape; nothing else from the start of the key.
fn visible_prefix(key: &str) -> &str {
    let Some(rest) = key.strip_prefix("gputw_") else {
        return "";
    };
    match rest.find('_') {
        Some(end) if end <= 8 && rest[..end].bytes().all(|byte| byte.is_ascii_lowercase()) => {
            &key[..6 + end + 1]
        }
        _ => "gputw_",
    }
}
```

- [ ] **Step 4: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml keys::`
Expected: 6 個測試 PASS。

- [ ] **Step 5: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先 fmt）。

```powershell
git add tray/src/lib.rs tray/src/keys/mod.rs tray/src/keys/name.rs tray/src/keys/secret.rs
git commit -m "Validate key names and keep keys out of logs and memory" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 7: 認證管理員存放區

**Files:**
- Modify: `tray/src/keys/mod.rs`, `tray/src/win.rs`
- Create: `tray/src/keys/vault.rs`

**Interfaces:**
- Consumes: `KeyName`、`Secret`、`zero_bytes`、`zero_wide`、`win::wide`、`instance::current`、feature `Win32_Security_Credentials`（Task 1）。
- Produces:
  - `gputw_mcp::keys::vault::Vault` trait：`read(&self, name: &KeyName) -> io::Result<Option<Secret>>`、`write(&self, name: &KeyName, secret: &Secret) -> io::Result<()>`、`delete(&self, name: &KeyName) -> io::Result<bool>`（不存在時 `Ok(false)`）、`names(&self) -> io::Result<Vec<KeyName>>`（排序）。
  - `vault::CredentialVault`：`for_instance(instance: Option<&str>) -> CredentialVault`、`current() -> io::Result<CredentialVault>`、`target(&self, name: &KeyName) -> String`。
  - `vault::target_prefix(instance: Option<&str>) -> String`、`vault::is_unavailable(error: &io::Error) -> bool`（`ERROR_NO_SUCH_LOGON_SESSION` 或 `ERROR_ACCESS_DENIED`）。
  - 測試專用：`vault::MemoryVault`（`Default`；`with(entries: &[(&str, &str)]) -> MemoryVault`；欄位 `pub keys: RefCell<BTreeMap<KeyName, String>>`、`pub unavailable: Cell<bool>`）。
  - `gputw_mcp::win::from_wide_ptr(text: *const u16) -> String`（`unsafe fn`）。

- [ ] **Step 1: 寫測試**

在 `tray/src/win.rs` 加入：

```rust
/// Copies a NUL-terminated UTF-16 string.
///
/// # Safety
///
/// `text` must be null or point to a NUL-terminated UTF-16 string.
pub unsafe fn from_wide_ptr(text: *const u16) -> String {
    if text.is_null() {
        return String::new();
    }
    let mut length = 0;
    while unsafe { *text.add(length) } != 0 {
        length += 1;
    }
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, length) })
}
```

在 `tray/src/keys/mod.rs` 加入 `pub mod vault;`。

建立 `tray/src/keys/vault.rs`，先放 trait、純函式、記憶體版與測試：

```rust
//! Named keys in Windows Credential Manager, one generic credential each.

use crate::instance;
use crate::keys::name::KeyName;
use crate::keys::secret::{zero_bytes, zero_wide, Secret};
use crate::win::{from_wide_ptr, wide};
use std::io;
use std::ptr::null_mut;
use std::slice;
use windows_sys::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_NOT_FOUND, ERROR_NO_SUCH_LOGON_SESSION,
};
use windows_sys::Win32::Security::Credentials::{
    CredDeleteW, CredEnumerateW, CredFree, CredReadW, CredWriteW, CREDENTIALW,
    CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
};

pub trait Vault {
    fn read(&self, name: &KeyName) -> io::Result<Option<Secret>>;
    fn write(&self, name: &KeyName, secret: &Secret) -> io::Result<()>;
    /// `Ok(false)` when no such key exists.
    fn delete(&self, name: &KeyName) -> io::Result<bool>;
    fn names(&self) -> io::Result<Vec<KeyName>>;
}

pub fn target_prefix(instance: Option<&str>) -> String {
    match instance {
        Some(name) => format!("GPUtw MCP.{name}/key/"),
        None => "GPUtw MCP/key/".to_owned(),
    }
}

/// Credential Manager refuses service logons and some sandboxes with these errors.
pub fn is_unavailable(error: &io::Error) -> bool {
    matches!(
        error.raw_os_error(),
        Some(code) if code == ERROR_NO_SUCH_LOGON_SESSION as i32 || code == ERROR_ACCESS_DENIED as i32
    )
}

fn not_found(error: &io::Error) -> bool {
    error.raw_os_error() == Some(ERROR_NOT_FOUND as i32)
}

pub struct CredentialVault {
    prefix: String,
}

impl CredentialVault {
    pub fn for_instance(instance: Option<&str>) -> Self {
        Self {
            prefix: target_prefix(instance),
        }
    }

    pub fn current() -> io::Result<Self> {
        Ok(Self::for_instance(instance::current()?.as_deref()))
    }

    pub fn target(&self, name: &KeyName) -> String {
        format!("{}{name}", self.prefix)
    }
}

#[cfg(test)]
#[derive(Default)]
pub struct MemoryVault {
    pub keys: std::cell::RefCell<std::collections::BTreeMap<KeyName, String>>,
    pub unavailable: std::cell::Cell<bool>,
}

#[cfg(test)]
impl MemoryVault {
    pub fn with(entries: &[(&str, &str)]) -> Self {
        let vault = Self::default();
        for (name, secret) in entries {
            vault
                .keys
                .borrow_mut()
                .insert(KeyName::parse(name).unwrap(), (*secret).to_owned());
        }
        vault
    }

    fn check(&self) -> io::Result<()> {
        if self.unavailable.get() {
            return Err(io::Error::from_raw_os_error(
                ERROR_NO_SUCH_LOGON_SESSION as i32,
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
impl Vault for MemoryVault {
    fn read(&self, name: &KeyName) -> io::Result<Option<Secret>> {
        self.check()?;
        Ok(self.keys.borrow().get(name).cloned().and_then(Secret::new))
    }

    fn write(&self, name: &KeyName, secret: &Secret) -> io::Result<()> {
        self.check()?;
        self.keys
            .borrow_mut()
            .insert(name.clone(), secret.expose().to_owned());
        Ok(())
    }

    fn delete(&self, name: &KeyName) -> io::Result<bool> {
        self.check()?;
        Ok(self.keys.borrow_mut().remove(name).is_some())
    }

    fn names(&self) -> io::Result<Vec<KeyName>> {
        self.check()?;
        Ok(self.keys.borrow().keys().cloned().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_carry_the_test_group() {
        let name = KeyName::parse("school").unwrap();
        assert_eq!(CredentialVault::for_instance(None).target(&name), "GPUtw MCP/key/school");
        assert_eq!(
            CredentialVault::for_instance(Some("test-1")).target(&name),
            "GPUtw MCP.test-1/key/school"
        );
    }

    #[test]
    fn sandbox_errors_count_as_unavailable() {
        assert!(is_unavailable(&io::Error::from_raw_os_error(1312)));
        assert!(is_unavailable(&io::Error::from_raw_os_error(5)));
        assert!(!is_unavailable(&io::Error::from_raw_os_error(1168)));
    }

    #[test]
    #[ignore = "uses the real Windows Credential Manager"]
    fn credential_vault_round_trip() {
        let vault = CredentialVault::for_instance(Some(&format!("unit-{}", std::process::id())));
        let name = KeyName::parse("roundtrip").unwrap();
        let secret = Secret::from_input("gputw_live_unit_test_value_1234").unwrap();
        vault.write(&name, &secret).unwrap();
        assert_eq!(vault.read(&name).unwrap().unwrap().expose(), secret.expose());
        assert_eq!(vault.names().unwrap(), [name.clone()]);
        assert!(vault.delete(&name).unwrap());
        assert!(vault.read(&name).unwrap().is_none());
        assert!(!vault.delete(&name).unwrap());
    }
}
```

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml credential_vault_round_trip -- --ignored`
Expected: 編譯錯誤 `the trait bound CredentialVault: Vault is not satisfied`（`read` 等方法不存在）。

- [ ] **Step 3: 實作 `CredentialVault`**

在 `tray/src/keys/vault.rs` 的 `impl CredentialVault` 之後加入：

```rust
/// A credential returned by CredReadW. Drop zeroes the blob before freeing it.
struct Credential(*mut CREDENTIALW);

impl Credential {
    fn blob(&self) -> &[u8] {
        let credential = unsafe { &*self.0 };
        if credential.CredentialBlob.is_null() {
            return &[];
        }
        unsafe {
            slice::from_raw_parts(
                credential.CredentialBlob,
                credential.CredentialBlobSize as usize,
            )
        }
    }
}

impl Drop for Credential {
    fn drop(&mut self) {
        unsafe {
            zero_blob(&*self.0);
            CredFree(self.0.cast_const().cast());
        }
    }
}

fn zero_blob(credential: &CREDENTIALW) {
    if !credential.CredentialBlob.is_null() {
        zero_bytes(unsafe {
            slice::from_raw_parts_mut(
                credential.CredentialBlob,
                credential.CredentialBlobSize as usize,
            )
        });
    }
}

fn invalid_blob() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Stored key is not UTF-16 text")
}

impl Vault for CredentialVault {
    fn read(&self, name: &KeyName) -> io::Result<Option<Secret>> {
        let target = wide(&self.target(name));
        let mut raw: *mut CREDENTIALW = null_mut();
        if unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut raw) } == 0 {
            let error = io::Error::last_os_error();
            return if not_found(&error) { Ok(None) } else { Err(error) };
        }
        let credential = Credential(raw);
        let blob = credential.blob();
        if blob.is_empty() || !blob.len().is_multiple_of(2) {
            return Err(invalid_blob());
        }
        let mut units: Vec<u16> = blob
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        let text = String::from_utf16(&units);
        zero_wide(&mut units);
        Ok(Secret::new(text.map_err(|_| invalid_blob())?))
    }

    fn write(&self, name: &KeyName, secret: &Secret) -> io::Result<()> {
        let mut target = wide(&self.target(name));
        let mut user = wide(name.as_str());
        let mut comment = wide("GPUtw MCP");
        let mut blob: Vec<u8> = secret
            .expose()
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        let credential = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: target.as_mut_ptr(),
            Comment: comment.as_mut_ptr(),
            CredentialBlobSize: blob.len() as u32,
            CredentialBlob: blob.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            UserName: user.as_mut_ptr(),
            ..Default::default()
        };
        let written = unsafe { CredWriteW(&credential, 0) } != 0;
        let error = io::Error::last_os_error();
        zero_bytes(&mut blob);
        if written {
            Ok(())
        } else {
            Err(error)
        }
    }

    fn delete(&self, name: &KeyName) -> io::Result<bool> {
        let target = wide(&self.target(name));
        if unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) } != 0 {
            return Ok(true);
        }
        let error = io::Error::last_os_error();
        if not_found(&error) {
            Ok(false)
        } else {
            Err(error)
        }
    }

    fn names(&self) -> io::Result<Vec<KeyName>> {
        let filter = wide(&format!("{}*", self.prefix));
        let mut count = 0;
        let mut list: *mut *mut CREDENTIALW = null_mut();
        if unsafe { CredEnumerateW(filter.as_ptr(), 0, &mut count, &mut list) } == 0 {
            let error = io::Error::last_os_error();
            return if not_found(&error) { Ok(Vec::new()) } else { Err(error) };
        }
        let mut names = Vec::new();
        for index in 0..count as usize {
            let credential = unsafe { &**list.add(index) };
            zero_blob(credential);
            let target = unsafe { from_wide_ptr(credential.TargetName) };
            if let Some(name) = target.strip_prefix(&self.prefix).and_then(KeyName::parse) {
                names.push(name);
            }
        }
        unsafe { CredFree(list.cast_const().cast()) };
        names.sort();
        Ok(names)
    }
}
```

- [ ] **Step 4: 跑測試（含實際認證管理員）**

```powershell
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml vault
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml credential_vault_round_trip -- --ignored
```

Expected：第一個指令 2 個 PASS、1 個 ignored；第二個指令（互動登入的 Windows 工作階段）1 個 PASS。CI 以服務身分執行，認證管理員可能無法使用，所以這個測試標為 `#[ignore]`。

- [ ] **Step 5: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先 fmt）。

```powershell
git add tray/src/win.rs tray/src/keys/mod.rs tray/src/keys/vault.rs
git commit -m "Store named keys in Windows Credential Manager" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 8: `keys.json`

**Files:**
- Modify: `tray/src/keys/mod.rs`
- Create: `tray/src/keys/store.rs`

**Interfaces:**
- Consumes: `Date`、`DataDir`、`KeyName`。
- Produces:
  - `gputw_mcp::keys::store::FILE: &str = "keys.json"`、`SCHEMA_VERSION: u64 = 1`。
  - `store::Verdict { Valid, Rejected, Forbidden }`（`Copy`）：`as_str(self) -> &'static str`（`valid`、`rejected`、`forbidden`）、`parse(text: &str) -> Option<Verdict>`。
  - `store::Reminder { Days14, Days3, Today }`（`Copy`, `Ord`）：`as_str(self)`（`14d`、`3d`、`0d`）、`parse(text: &str) -> Option<Reminder>`。
  - `store::KeyRecord`（`Clone`, `Default`, `PartialEq`）：`pub expires: Option<Date>`、`pub checked_at: Option<u64>`、`pub verdict: Option<Verdict>`、`pub reminders: Vec<Reminder>`。
  - `store::KeyFile`（`Clone`, `Default`, `PartialEq`）：`pub default: Option<KeyName>`、`pub keys: BTreeMap<KeyName, KeyRecord>`；`from_json(value: &Value) -> KeyFile`、`to_json(&self) -> Value`、`load(dir: &DataDir) -> KeyFile`、`save(&self, dir: &DataDir) -> io::Result<()>`、`reconcile(&mut self, present: &[KeyName]) -> bool`（回傳是否有變動）。

- [ ] **Step 1: 寫測試**

在 `tray/src/keys/mod.rs` 加入 `pub mod store;`。建立 `tray/src/keys/store.rs`：

```rust
//! `keys.json`: what the launcher remembers about each named key besides the secret.

use crate::clock::Date;
use crate::data::DataDir;
use crate::keys::name::KeyName;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::io;

pub const FILE: &str = "keys.json";
pub const SCHEMA_VERSION: u64 = 1;

/// The last answer GPUtw gave for a key. Network failures never change it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Valid,
    Rejected,
    Forbidden,
}

impl Verdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Valid => "valid",
            Verdict::Rejected => "rejected",
            Verdict::Forbidden => "forbidden",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Verdict::Valid, Verdict::Rejected, Verdict::Forbidden]
            .into_iter()
            .find(|verdict| verdict.as_str() == text)
    }
}

/// Expiry reminders already shown: 14 days before, 3 days before, and on the day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reminder {
    Days14,
    Days3,
    Today,
}

impl Reminder {
    pub fn as_str(self) -> &'static str {
        match self {
            Reminder::Days14 => "14d",
            Reminder::Days3 => "3d",
            Reminder::Today => "0d",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Reminder::Days14, Reminder::Days3, Reminder::Today]
            .into_iter()
            .find(|reminder| reminder.as_str() == text)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyRecord {
    pub expires: Option<Date>,
    pub checked_at: Option<u64>,
    pub verdict: Option<Verdict>,
    pub reminders: Vec<Reminder>,
}

impl KeyRecord {
    fn from_json(value: &Value) -> Self {
        Self {
            expires: value["expires"].as_str().and_then(Date::parse),
            checked_at: value["checkedAt"].as_u64(),
            verdict: value["verdict"].as_str().and_then(Verdict::parse),
            reminders: value["reminders"]
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| item.as_str().and_then(Reminder::parse))
                        .collect()
                })
                .unwrap_or_default(),
        }
    }

    fn to_json(&self) -> Value {
        json!({
            "expires": self.expires.map(|date| date.to_string()),
            "checkedAt": self.checked_at,
            "verdict": self.verdict.map(Verdict::as_str),
            "reminders": self.reminders.iter().copied().map(Reminder::as_str).collect::<Vec<_>>(),
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyFile {
    pub default: Option<KeyName>,
    pub keys: BTreeMap<KeyName, KeyRecord>,
}

impl KeyFile {
    pub fn from_json(value: &Value) -> Self {
        let _ = value;
        Self::default()
    }

    pub fn to_json(&self) -> Value {
        let keys: Map<String, Value> = self
            .keys
            .iter()
            .map(|(name, record)| (name.to_string(), record.to_json()))
            .collect();
        json!({
            "schemaVersion": SCHEMA_VERSION,
            "default": self.default.as_ref().map(KeyName::as_str),
            "keys": keys,
        })
    }

    pub fn load(dir: &DataDir) -> Self {
        dir.read_json(FILE)
            .map(|value| Self::from_json(&value))
            .unwrap_or_default()
    }

    pub fn save(&self, dir: &DataDir) -> io::Result<()> {
        dir.write_json(FILE, &self.to_json())
    }

    /// Credential Manager decides which keys exist; this file follows it.
    pub fn reconcile(&mut self, present: &[KeyName]) -> bool {
        let _ = present;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::TestDir;

    fn name(text: &str) -> KeyName {
        KeyName::parse(text).unwrap()
    }

    fn sample() -> KeyFile {
        let mut file = KeyFile {
            default: Some(name("school")),
            ..KeyFile::default()
        };
        file.keys.insert(
            name("school"),
            KeyRecord {
                expires: Date::parse("2027-01-31"),
                checked_at: Some(1_765_000_000),
                verdict: Some(Verdict::Valid),
                reminders: vec![Reminder::Days14],
            },
        );
        file.keys.insert(name("lab"), KeyRecord::default());
        file
    }

    #[test]
    fn key_file_round_trips_through_disk() {
        let test = TestDir::create();
        sample().save(&test.dir).unwrap();
        assert_eq!(KeyFile::load(&test.dir), sample());
        assert_eq!(test.dir.read_json(FILE).unwrap()["schemaVersion"], 1);
    }

    #[test]
    fn unknown_values_are_ignored() {
        let file = KeyFile::from_json(&json!({
            "default": "Bad Name",
            "keys": {
                "ok": {"expires": "2027-02-30", "verdict": "maybe", "reminders": ["14d", "1y"]},
                "Not Valid": {}
            }
        }));
        assert_eq!(file.default, None);
        assert_eq!(file.keys.len(), 1);
        assert_eq!(
            file.keys[&name("ok")],
            KeyRecord {
                reminders: vec![Reminder::Days14],
                ..KeyRecord::default()
            }
        );
    }

    #[test]
    fn reconcile_follows_credential_manager() {
        let mut file = sample();
        assert!(file.reconcile(&[name("lab"), name("new")]));
        assert_eq!(file.default, None);
        assert_eq!(file.keys.keys().cloned().collect::<Vec<_>>(), [name("lab"), name("new")]);
        assert!(!file.reconcile(&[name("lab"), name("new")]));
    }
}
```

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml store`
Expected: 3 個測試 FAIL。

- [ ] **Step 3: 實作**

把 `from_json` 與 `reconcile` 換成：

```rust
    pub fn from_json(value: &Value) -> Self {
        let keys = value["keys"]
            .as_object()
            .map(|object| {
                object
                    .iter()
                    .filter_map(|(name, record)| {
                        Some((KeyName::parse(name)?, KeyRecord::from_json(record)))
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            default: value["default"].as_str().and_then(KeyName::parse),
            keys,
        }
    }
```

```rust
    pub fn reconcile(&mut self, present: &[KeyName]) -> bool {
        let before = self.clone();
        self.keys.retain(|name, _| present.contains(name));
        for name in present {
            self.keys.entry(name.clone()).or_default();
        }
        if self
            .default
            .as_ref()
            .is_some_and(|name| !present.contains(name))
        {
            self.default = None;
        }
        *self != before
    }
```

- [ ] **Step 4: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml store`
Expected: 3 個測試 PASS。

- [ ] **Step 5: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先 fmt）。

```powershell
git add tray/src/keys/mod.rs tray/src/keys/store.rs
git commit -m "Keep key metadata in keys.json, following Credential Manager" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 9: WinHTTP 抽出與金鑰有效性探測

**Files:**
- Create: `tray/src/http.rs`, `tray/src/keys/probe.rs`
- Modify: `tray/src/lib.rs`, `tray/src/keys/mod.rs`, `tray/src/updates.rs:1-18,160-270`

**Interfaces:**
- Consumes: `Secret`、`zero_wide`、`wide`、`Verdict`。
- Produces:
  - `gputw_mcp::http::Response { pub status: u32, pub body: Vec<u8> }`、`http::get(host: &str, path: &str, bearer: Option<&Secret>) -> io::Result<Response>`（任何 HTTP 狀態都回傳 `Ok`；連線、TLS、逾時錯誤回傳 `Err`；不跟隨轉址；本文上限 1 MiB）。
  - `gputw_mcp::keys::probe::API_HOST = "api.gputw.ai"`、`AUTH_PATH = "/api/auth/me"`。
  - `probe::Probe { Valid, Rejected, Forbidden, Unreachable }`（`Copy`）：`verdict(self) -> Option<Verdict>`、`as_str(self) -> &'static str`（`valid`、`rejected`、`forbidden`、`unreachable`）。
  - `probe::classify(status: io::Result<u32>) -> Probe`。
  - `probe::Prober` trait：`probe(&self, secret: &Secret) -> Probe`。`probe::GpuTwProber`（unit struct）實作它。
  - 測試專用：`probe::FixedProber`（`returning(result: Probe) -> FixedProber`；欄位 `pub result: Cell<Probe>`、`pub calls: Cell<u32>`）。

- [ ] **Step 1: 寫測試**

在 `tray/src/keys/mod.rs` 加入 `pub mod probe;`。建立 `tray/src/keys/probe.rs`：

```rust
//! Asks GPUtw whether a key is accepted.

use crate::http;
use crate::keys::secret::Secret;
use crate::keys::store::Verdict;
use std::io;

pub const API_HOST: &str = "api.gputw.ai";
pub const AUTH_PATH: &str = "/api/auth/me";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    Valid,
    /// HTTP 401. The reason is unknown, so this is never reported as an expired key.
    Rejected,
    /// HTTP 403: the key works but lacks a scope.
    Forbidden,
    /// Any other status or a network error. The previous result stays.
    Unreachable,
}

impl Probe {
    pub fn verdict(self) -> Option<Verdict> {
        match self {
            Probe::Valid => Some(Verdict::Valid),
            Probe::Rejected => Some(Verdict::Rejected),
            Probe::Forbidden => Some(Verdict::Forbidden),
            Probe::Unreachable => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Probe::Valid => "valid",
            Probe::Rejected => "rejected",
            Probe::Forbidden => "forbidden",
            Probe::Unreachable => "unreachable",
        }
    }
}

pub fn classify(status: io::Result<u32>) -> Probe {
    let _ = status;
    Probe::Unreachable
}

pub trait Prober {
    fn probe(&self, secret: &Secret) -> Probe;
}

pub struct GpuTwProber;

impl Prober for GpuTwProber {
    fn probe(&self, secret: &Secret) -> Probe {
        classify(http::get(API_HOST, AUTH_PATH, Some(secret)).map(|response| response.status))
    }
}

#[cfg(test)]
pub struct FixedProber {
    pub result: std::cell::Cell<Probe>,
    pub calls: std::cell::Cell<u32>,
}

#[cfg(test)]
impl FixedProber {
    pub fn returning(result: Probe) -> Self {
        Self {
            result: std::cell::Cell::new(result),
            calls: std::cell::Cell::new(0),
        }
    }
}

#[cfg(test)]
impl Prober for FixedProber {
    fn probe(&self, _secret: &Secret) -> Probe {
        self.calls.set(self.calls.get() + 1);
        self.result.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_map_to_probe_results() {
        assert_eq!(classify(Ok(200)), Probe::Valid);
        assert_eq!(classify(Ok(204)), Probe::Valid);
        assert_eq!(classify(Ok(401)), Probe::Rejected);
        assert_eq!(classify(Ok(403)), Probe::Forbidden);
        for status in [302, 404, 429, 500, 503] {
            assert_eq!(classify(Ok(status)), Probe::Unreachable, "{status}");
        }
        assert_eq!(classify(Err(io::Error::other("offline"))), Probe::Unreachable);
    }

    #[test]
    fn only_answers_from_gputw_change_the_stored_verdict() {
        assert_eq!(Probe::Rejected.verdict(), Some(Verdict::Rejected));
        assert_eq!(Probe::Unreachable.verdict(), None);
    }
}
```

建立 `tray/src/http.rs`：

```rust
//! HTTPS GET with WinHTTP: fixed hosts, no redirects, no cookies, 5 second timeouts.

use crate::keys::secret::{zero_wide, Secret};
use crate::win::wide;
use std::ffi::c_void;
use std::io;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Networking::WinHttp::*;

const MAX_RESPONSE: usize = 1_048_576;
const NETWORK_TIMEOUT_MS: i32 = 5_000;

pub struct Response {
    pub status: u32,
    pub body: Vec<u8>,
}

struct HttpHandle(*mut c_void);

impl HttpHandle {
    fn new(handle: *mut c_void) -> io::Result<Self> {
        if handle.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(Self(handle))
        }
    }
}

impl Drop for HttpHandle {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}

/// Request headers, zeroed on drop because they can carry the key.
struct Headers(Vec<u16>);

impl Drop for Headers {
    fn drop(&mut self) {
        zero_wide(&mut self.0);
    }
}

fn winhttp(result: i32) -> io::Result<()> {
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

pub fn get(host: &str, path: &str, bearer: Option<&Secret>) -> io::Result<Response> {
    let _ = (host, path, bearer);
    Err(io::Error::other("not implemented"))
}
```

在 `tray/src/lib.rs` 加入 `pub mod http;`。

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml probe`
Expected: `statuses_map_to_probe_results` FAIL。

- [ ] **Step 3: 實作**

在 `tray/src/keys/probe.rs` 把 `classify` 換成：

```rust
pub fn classify(status: io::Result<u32>) -> Probe {
    match status {
        Ok(200..=299) => Probe::Valid,
        Ok(401) => Probe::Rejected,
        Ok(403) => Probe::Forbidden,
        _ => Probe::Unreachable,
    }
}
```

在 `tray/src/http.rs` 把 `get` 換成（內容來自原本 `updates.rs` 的 `get_json`，改為回傳狀態碼並可加上授權標頭；`WINHTTP_FLAG_SECURE` 與停用 cookies、驗證、轉址的設定不變）：

```rust
pub fn get(host: &str, path: &str, bearer: Option<&Secret>) -> io::Result<Response> {
    unsafe {
        let agent = wide(concat!("GPUtw-MCP-Windows/", env!("CARGO_PKG_VERSION")));
        let session = HttpHandle::new(WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        winhttp(WinHttpSetTimeouts(
            session.0,
            NETWORK_TIMEOUT_MS,
            NETWORK_TIMEOUT_MS,
            NETWORK_TIMEOUT_MS,
            NETWORK_TIMEOUT_MS,
        ))?;
        let connection = HttpHandle::new(WinHttpConnect(session.0, wide(host).as_ptr(), 443, 0))?;
        let request = HttpHandle::new(WinHttpOpenRequest(
            connection.0,
            wide("GET").as_ptr(),
            wide(path).as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        let disabled =
            WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION | WINHTTP_DISABLE_REDIRECTS;
        winhttp(WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_DISABLE_FEATURE,
            (&raw const disabled).cast(),
            size_of::<u32>() as u32,
        ))?;
        // Reserve once so appending the key never reallocates and leaves a copy behind.
        let capacity = 128 + bearer.map_or(0, |secret| secret.expose().len());
        let mut headers = Headers(Vec::with_capacity(capacity));
        headers.0.extend("Accept: application/json\r\n".encode_utf16());
        if let Some(secret) = bearer {
            headers.0.extend("Authorization: Bearer ".encode_utf16());
            headers.0.extend(secret.expose().encode_utf16());
            headers.0.extend("\r\n".encode_utf16());
        }
        let length = headers.0.len() as u32;
        headers.0.push(0);
        winhttp(WinHttpSendRequest(
            request.0,
            headers.0.as_ptr(),
            length,
            null(),
            0,
            0,
            0,
        ))?;
        drop(headers);
        winhttp(WinHttpReceiveResponse(request.0, null_mut()))?;
        let mut status: u32 = 0;
        let mut size = size_of::<u32>() as u32;
        winhttp(WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&raw mut status).cast(),
            &mut size,
            null_mut(),
        ))?;

        let mut body = Vec::new();
        let mut chunk = [0; 8192];
        loop {
            let mut size = 0;
            winhttp(WinHttpReadData(
                request.0,
                chunk.as_mut_ptr().cast(),
                chunk.len() as u32,
                &mut size,
            ))?;
            if size == 0 {
                return Ok(Response { status, body });
            }
            if body.len() + size as usize > MAX_RESPONSE {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Response too large",
                ));
            }
            body.extend_from_slice(&chunk[..size as usize]);
        }
    }
}
```

在 `tray/src/updates.rs`：

1. import 區換成：

```rust
use crate::http;
use serde_json::{json, Value};
use std::env;
use std::fmt;
use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
```

2. 刪除常數 `MAX_RESPONSE` 與 `NETWORK_TIMEOUT_MS`。
3. 刪除 `struct HttpHandle`、它的兩個 `impl`、`fn winhttp`。
4. 把 `fn get_json` 整個換成：

```rust
fn get_json(host: &str, path: &str) -> io::Result<Value> {
    let response = http::get(host, path, None)?;
    if response.status != 200 {
        return Err(io::Error::other(format!("HTTP {}", response.status)));
    }
    parse_json(&response.body)
}
```

- [ ] **Step 4: 跑測試並手動確認網路路徑**

```powershell
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml
cargo +1.91.0 build --locked --manifest-path tray/Cargo.toml
& tray/target/debug/gputw-mcp.exe --check-updates
```

Expected：所有測試 PASS；`--check-updates` 印出含 `github` 與 `npm` 的 JSON（與改動前相同）。

- [ ] **Step 5: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先 fmt）。

```powershell
git add tray/src/lib.rs tray/src/http.rs tray/src/keys/mod.rs tray/src/keys/probe.rs tray/src/updates.rs
git commit -m "Probe API keys against GPUtw over the shared WinHTTP client" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 10: 金鑰狀態與到期提醒

**Files:**
- Modify: `tray/src/keys/mod.rs`, `tray/src/text.rs`
- Create: `tray/src/keys/status.rs`

**Interfaces:**
- Consumes: `Date`、`KeyRecord`、`Verdict`、`Reminder`、`Text`、`fill`。
- Produces:
  - `gputw_mcp::keys::status::REMINDER_DAYS: i64 = 14`。
  - `status::KeyState { Unchecked, Valid, Forbidden, Rejected, Expiring(i64), Expired }`（`Copy`；`Expiring` 帶剩餘天數 0-14）：`as_str(self) -> &'static str`（`unchecked`、`valid`、`forbidden`、`rejected`、`expiring`、`expired`）、`days_left(self) -> Option<i64>`、`needs_attention(self) -> bool`（`Rejected`、`Expired`、`Expiring`）、`label(self, text: &Text) -> String`。
  - `status::state(record: &KeyRecord, today: Date) -> KeyState`（優先順序：金鑰無效 → 已過到期日 → 即將到期 → 權限不足／有效／未檢查）。
  - `status::reminder_stage(days_left: i64) -> Option<Reminder>`、`status::due_reminder(record: &KeyRecord, today: Date) -> Option<Reminder>`、`status::probe_due(record: &KeyRecord, now: u64, max_age: u64) -> bool`。
  - 新字串：`status_unchecked`、`status_valid`、`status_forbidden`、`status_rejected`、`status_expired`、`status_expiring`、`status_expires_today`。

- [ ] **Step 1: 寫測試**

在 `tray/src/keys/mod.rs` 加入 `pub mod status;`。在 `tray/src/text.rs` 的 `texts!` 最後加入：

```rust
    status_unchecked: "未檢查", "Not checked";
    status_valid: "有效", "Valid";
    status_forbidden: "權限不足", "Missing permission";
    status_rejected: "金鑰無效", "Rejected";
    status_expired: "已過到期日", "Past expiry date";
    status_expiring: "{days} 天後到期", "Expires in {days} days";
    status_expires_today: "今天到期", "Expires today";
```

建立 `tray/src/keys/status.rs`：

```rust
//! What to show for a key, and when to remind about its expiry date.

use crate::clock::Date;
use crate::keys::store::{KeyRecord, Reminder, Verdict};
use crate::text::{fill, Text};

pub const REMINDER_DAYS: i64 = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyState {
    Unchecked,
    Valid,
    Forbidden,
    Rejected,
    /// Days left until the expiry date, from 0 to 14.
    Expiring(i64),
    Expired,
}

impl KeyState {
    pub fn as_str(self) -> &'static str {
        match self {
            KeyState::Unchecked => "unchecked",
            KeyState::Valid => "valid",
            KeyState::Forbidden => "forbidden",
            KeyState::Rejected => "rejected",
            KeyState::Expiring(_) => "expiring",
            KeyState::Expired => "expired",
        }
    }

    pub fn days_left(self) -> Option<i64> {
        match self {
            KeyState::Expiring(days) => Some(days),
            _ => None,
        }
    }

    pub fn needs_attention(self) -> bool {
        matches!(
            self,
            KeyState::Rejected | KeyState::Expired | KeyState::Expiring(_)
        )
    }

    pub fn label(self, text: &Text) -> String {
        match self {
            KeyState::Unchecked => text.status_unchecked.to_owned(),
            KeyState::Valid => text.status_valid.to_owned(),
            KeyState::Forbidden => text.status_forbidden.to_owned(),
            KeyState::Rejected => text.status_rejected.to_owned(),
            KeyState::Expiring(0) => text.status_expires_today.to_owned(),
            KeyState::Expiring(days) => fill(text.status_expiring, &[("days", &days.to_string())]),
            KeyState::Expired => text.status_expired.to_owned(),
        }
    }
}

pub fn state(record: &KeyRecord, today: Date) -> KeyState {
    let _ = (record, today);
    KeyState::Unchecked
}

pub fn reminder_stage(days_left: i64) -> Option<Reminder> {
    let _ = days_left;
    None
}

/// The reminder to show now, if its stage has not been shown for this key yet.
pub fn due_reminder(record: &KeyRecord, today: Date) -> Option<Reminder> {
    let _ = (record, today);
    None
}

pub fn probe_due(record: &KeyRecord, now: u64, max_age: u64) -> bool {
    record
        .checked_at
        .is_none_or(|checked| now < checked || now - checked >= max_age)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::EN;

    fn today() -> Date {
        Date::new(2026, 12, 8).unwrap()
    }

    fn expiring_in(days: i64) -> KeyRecord {
        KeyRecord {
            expires: Some(Date::from_days(today().days_from_epoch() + days)),
            verdict: Some(Verdict::Valid),
            ..KeyRecord::default()
        }
    }

    #[test]
    fn rejection_takes_precedence_over_expiry() {
        let record = KeyRecord {
            verdict: Some(Verdict::Rejected),
            ..expiring_in(-3)
        };
        assert_eq!(state(&record, today()), KeyState::Rejected);
    }

    #[test]
    fn expiry_dates_drive_the_state() {
        assert_eq!(state(&expiring_in(-1), today()), KeyState::Expired);
        assert_eq!(state(&expiring_in(0), today()), KeyState::Expiring(0));
        assert_eq!(state(&expiring_in(14), today()), KeyState::Expiring(14));
        assert_eq!(state(&expiring_in(15), today()), KeyState::Valid);
        assert_eq!(state(&KeyRecord::default(), today()), KeyState::Unchecked);
        let forbidden = KeyRecord {
            verdict: Some(Verdict::Forbidden),
            ..KeyRecord::default()
        };
        assert_eq!(state(&forbidden, today()), KeyState::Forbidden);
    }

    #[test]
    fn reminder_stages_follow_14_3_and_0_days() {
        assert_eq!(reminder_stage(15), None);
        assert_eq!(reminder_stage(14), Some(Reminder::Days14));
        assert_eq!(reminder_stage(4), Some(Reminder::Days14));
        assert_eq!(reminder_stage(3), Some(Reminder::Days3));
        assert_eq!(reminder_stage(1), Some(Reminder::Days3));
        assert_eq!(reminder_stage(0), Some(Reminder::Today));
        assert_eq!(reminder_stage(-1), None);
    }

    #[test]
    fn each_reminder_is_shown_once() {
        let mut record = expiring_in(10);
        assert_eq!(due_reminder(&record, today()), Some(Reminder::Days14));
        record.reminders.push(Reminder::Days14);
        assert_eq!(due_reminder(&record, today()), None);
        let first_seen_late = expiring_in(2);
        assert_eq!(due_reminder(&first_seen_late, today()), Some(Reminder::Days3));
        assert_eq!(due_reminder(&KeyRecord::default(), today()), None);
    }

    #[test]
    fn probes_repeat_after_the_maximum_age_or_a_clock_change() {
        let record = KeyRecord {
            checked_at: Some(1_000),
            ..KeyRecord::default()
        };
        assert!(!probe_due(&record, 1_000 + 3_599, 3_600));
        assert!(probe_due(&record, 1_000 + 3_600, 3_600));
        assert!(probe_due(&record, 999, 3_600));
        assert!(probe_due(&KeyRecord::default(), 0, 3_600));
    }

    #[test]
    fn labels_use_the_text_table() {
        assert_eq!(KeyState::Expiring(3).label(&EN), "Expires in 3 days");
        assert_eq!(KeyState::Expiring(0).label(&EN), "Expires today");
        assert!(KeyState::Expired.needs_attention());
        assert!(!KeyState::Forbidden.needs_attention());
    }
}
```

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml status`
Expected: `rejection_takes_precedence_over_expiry`、`expiry_dates_drive_the_state`、`reminder_stages_follow_14_3_and_0_days`、`each_reminder_is_shown_once` FAIL。

- [ ] **Step 3: 實作**

把 `state`、`reminder_stage`、`due_reminder` 換成：

```rust
pub fn state(record: &KeyRecord, today: Date) -> KeyState {
    if record.verdict == Some(Verdict::Rejected) {
        return KeyState::Rejected;
    }
    if let Some(expires) = record.expires {
        let left = today.days_until(expires);
        if left < 0 {
            return KeyState::Expired;
        }
        if left <= REMINDER_DAYS {
            return KeyState::Expiring(left);
        }
    }
    match record.verdict {
        Some(Verdict::Valid) => KeyState::Valid,
        Some(Verdict::Forbidden) => KeyState::Forbidden,
        Some(Verdict::Rejected) => KeyState::Rejected,
        None => KeyState::Unchecked,
    }
}

pub fn reminder_stage(days_left: i64) -> Option<Reminder> {
    match days_left {
        0 => Some(Reminder::Today),
        1..=3 => Some(Reminder::Days3),
        4..=REMINDER_DAYS => Some(Reminder::Days14),
        _ => None,
    }
}

pub fn due_reminder(record: &KeyRecord, today: Date) -> Option<Reminder> {
    let stage = reminder_stage(today.days_until(record.expires?))?;
    (!record.reminders.contains(&stage)).then_some(stage)
}
```

- [ ] **Step 4: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml status`
Expected: 6 個測試 PASS。

- [ ] **Step 5: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先 fmt）。

```powershell
git add tray/src/keys/mod.rs tray/src/keys/status.rs tray/src/text.rs
git commit -m "Derive key status and expiry reminders" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 11: `KeyManager`（新增、輪替、改名、移除、預設、檢測）

CLI、管理視窗與 `--stdio` 背景檢測共用這一層。它只依賴 trait，測試全部用記憶體版本。

**Files:**
- Modify: `tray/src/keys/mod.rs`, `tray/src/text.rs`
- Create: `tray/src/keys/manager.rs`

**Interfaces:**
- Consumes: `Vault`、`vault::is_unavailable`、`Prober`、`Probe`、`Clock`、`DataDir`、`KeyFile`、`KeyRecord`、`Reminder`、`status::{state, due_reminder, probe_due, KeyState}`、`Secret`、`Date`、`text::{t, fill}`、`instance::suffix`、`win::{shared, wide, Handle}`。
- Produces:
  - `gputw_mcp::keys::manager::SESSION_PROBE_AGE: u64 = 3600`、`DAILY_PROBE_AGE: u64 = 86400`。
  - `manager::KeyError { NotFound(KeyName), Exists(KeyName), Io(io::Error) }`：`Display`（本地化）、`From<io::Error>`、`std::error::Error`。
  - `manager::KeyEntry { pub name: KeyName, pub is_default: bool, pub tail: String, pub expires: Option<Date>, pub state: KeyState, pub checked_at: Option<u64> }`。
  - `manager::NewKey { pub name: KeyName, pub secret: Secret, pub expires: Option<Date>, pub make_default: bool }`。
  - `manager::SessionCheck { pub state: KeyState, pub reminder: Option<Reminder>, pub probed: Option<Probe>, pub expires: Option<Date> }`（`Debug`, `Clone`, `Copy`, `PartialEq`）。
  - `manager::CheckResult = Result<(KeyState, Option<Probe>), KeyError>`。
  - `manager::KeyManager<'a> { pub vault: &'a dyn Vault, pub prober: &'a dyn Prober, pub clock: &'a dyn Clock, pub dir: &'a DataDir }`，方法：
    - `load(&self) -> io::Result<KeyFile>`（依認證管理員修正 `keys.json`；認證管理員一支金鑰都列不出來、`keys.json` 卻有金鑰時，只在記憶體中移除，不寫回檔案，避免沙箱或另一個帳號清掉預設金鑰、到期日與提醒紀錄）
    - `list(&self) -> io::Result<Vec<KeyEntry>>`
    - `exists(&self, name: &KeyName) -> io::Result<bool>`
    - `read_secret(&self, name: &KeyName) -> Result<Secret, KeyError>`
    - `probe(&self, secret: &Secret) -> Probe`
    - `save_key(&self, key: NewKey, probe: Option<Probe>, replace: bool) -> Result<(), KeyError>`（`replace = false` 為新增，`true` 為輪替；到期日、檢測紀錄、提醒全部重設）
    - `rename(&self, old: &KeyName, new: &KeyName) -> Result<bool, KeyError>`（回傳舊名稱是否為預設金鑰）
    - `remove(&self, name: &KeyName) -> Result<bool, KeyError>`（回傳是否為預設金鑰）
    - `default_key(&self) -> io::Result<Option<KeyName>>`
    - `set_default(&self, name: Option<&KeyName>) -> Result<(), KeyError>`
    - `set_expiry(&self, name: &KeyName, expires: Option<Date>) -> Result<(), KeyError>`
    - `record_probe(&self, name: &KeyName, probe: Probe) -> Result<KeyState, KeyError>`
    - `check(&self, name: &KeyName, max_age: Option<u64>) -> CheckResult`（`None` 表示一定探測）
    - `check_all(&self, max_age: Option<u64>) -> io::Result<Vec<(KeyName, CheckResult)>>`
    - `session_check(&self, name: &KeyName) -> Result<SessionCheck, KeyError>`（只計算到期的提醒，不寫入 `keys.json`）
    - `claim_reminder(&self, name: &KeyName, stage: Reminder) -> Result<bool, KeyError>`（在鎖內記下提醒；回傳 `true` 表示由這次呼叫記下，該連線負責顯示；已有其他連線記下時回傳 `false`）
    - `release_reminder(&self, name: &KeyName, stage: Reminder) -> Result<(), KeyError>`（通知沒送出時撤回紀錄，讓下一個連線重試）
  - 每個「讀取、修改、寫回」`keys.json` 的方法都經過私有的 `update`，以跨行程具名 mutex `Local\GPUtwMcp.Keys{suffix}`（`win::shared` 檢查擁有者）保護；探測在鎖外進行。
    - `import(&self, secret: Secret, name: KeyName, probe: Option<Probe>) -> Result<bool, KeyError>`（沒有預設金鑰時設為預設，回傳是否設為預設）
  - 新字串：`key_not_found`、`key_exists`、`vault_unavailable`。

- [ ] **Step 1: 寫測試**

在 `tray/src/keys/mod.rs` 加入 `pub mod manager;`。在 `tray/src/text.rs` 的 `texts!` 最後加入：

```rust
    key_not_found: "找不到金鑰「{name}」。", "Key “{name}” was not found.";
    key_exists: "已經有名為「{name}」的金鑰。要換成新的金鑰，請用「更換金鑰」或 key rotate。", "A key named “{name}” already exists. Use Replace key or key rotate to change it.";
    vault_unavailable: "無法使用 Windows 認證管理員。若在 AI 工具的沙箱中執行，請改在一般終端機或管理視窗操作。", "Windows Credential Manager is unavailable. If you are inside an AI tool's sandbox, use a regular terminal or the manager window instead.";
```

建立 `tray/src/keys/manager.rs`：

```rust
//! Key operations shared by the CLI, the manager window and `--stdio`.

use crate::clock::{Clock, Date};
use crate::data::DataDir;
use crate::instance;
use crate::keys::name::KeyName;
use crate::keys::probe::{Probe, Prober};
use crate::keys::secret::Secret;
use crate::keys::status::{self, KeyState};
use crate::keys::store::{KeyFile, KeyRecord, Reminder};
use crate::keys::vault::{self, Vault};
use crate::text::{fill, t};
use crate::win::{shared, wide, Handle};
use std::fmt;
use std::io;
use std::ptr::null;
use windows_sys::Win32::Foundation::{WAIT_ABANDONED, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows_sys::Win32::System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject};

pub const SESSION_PROBE_AGE: u64 = 60 * 60;
pub const DAILY_PROBE_AGE: u64 = 24 * 60 * 60;
/// How long a `keys.json` update waits for another process to finish its own.
const LOCK_WAIT_MS: u32 = 10_000;

/// Serializes read-modify-write of `keys.json` across every `--stdio` process, the CLI and
/// the manager window. The mutex is recursive, so `update` may call `load` while holding it.
struct KeysLock(Handle);

impl KeysLock {
    fn acquire() -> io::Result<Self> {
        let name = wide(&format!("Local\\GPUtwMcp.Keys{}", instance::suffix()?));
        let mutex = shared(Handle::new(unsafe { CreateMutexW(null(), 0, name.as_ptr()) })?)?;
        match unsafe { WaitForSingleObject(mutex.raw(), LOCK_WAIT_MS) } {
            WAIT_OBJECT_0 | WAIT_ABANDONED => Ok(Self(mutex)),
            WAIT_TIMEOUT => Err(io::Error::from(io::ErrorKind::TimedOut)),
            _ => Err(io::Error::last_os_error()),
        }
    }
}

impl Drop for KeysLock {
    fn drop(&mut self) {
        unsafe { ReleaseMutex(self.0.raw()) };
    }
}

#[derive(Debug)]
pub enum KeyError {
    NotFound(KeyName),
    Exists(KeyName),
    Io(io::Error),
}

impl From<io::Error> for KeyError {
    fn from(error: io::Error) -> Self {
        KeyError::Io(error)
    }
}

impl fmt::Display for KeyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = t();
        match self {
            KeyError::NotFound(name) => {
                formatter.write_str(&fill(text.key_not_found, &[("name", name.as_str())]))
            }
            KeyError::Exists(name) => {
                formatter.write_str(&fill(text.key_exists, &[("name", name.as_str())]))
            }
            KeyError::Io(error) if vault::is_unavailable(error) => {
                formatter.write_str(text.vault_unavailable)
            }
            KeyError::Io(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for KeyError {}

pub struct KeyEntry {
    pub name: KeyName,
    pub is_default: bool,
    pub tail: String,
    pub expires: Option<Date>,
    pub state: KeyState,
    pub checked_at: Option<u64>,
}

pub struct NewKey {
    pub name: KeyName,
    pub secret: Secret,
    pub expires: Option<Date>,
    pub make_default: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionCheck {
    pub state: KeyState,
    pub reminder: Option<Reminder>,
    pub probed: Option<Probe>,
    pub expires: Option<Date>,
}

pub type CheckResult = Result<(KeyState, Option<Probe>), KeyError>;

pub struct KeyManager<'a> {
    pub vault: &'a dyn Vault,
    pub prober: &'a dyn Prober,
    pub clock: &'a dyn Clock,
    pub dir: &'a DataDir,
}

impl KeyManager<'_> {
    pub fn load(&self) -> io::Result<KeyFile> {
        let names = self.vault.names()?;
        let mut file = KeyFile::load(self.dir);
        // An empty Credential Manager next to a keys.json that lists keys usually means this
        // process cannot see the user's vault (for example a sandbox running as another
        // account). Drop the keys in memory only, so the default key, expiry dates and
        // reminder history survive.
        if !file.reconcile(&names) || names.is_empty() {
            return Ok(file);
        }
        let _lock = KeysLock::acquire()?;
        let mut file = KeyFile::load(self.dir);
        if file.reconcile(&names) {
            let _ = file.save(self.dir);
        }
        Ok(file)
    }

    /// Loads `keys.json`, applies `change` and saves the result, all under `KeysLock`.
    fn update<T>(
        &self,
        change: impl FnOnce(&mut KeyFile) -> Result<T, KeyError>,
    ) -> Result<T, KeyError> {
        let _lock = KeysLock::acquire()?;
        let mut file = self.load()?;
        let value = change(&mut file)?;
        file.save(self.dir)?;
        Ok(value)
    }

    fn not_found(name: &KeyName) -> KeyError {
        KeyError::NotFound(name.clone())
    }

    pub fn list(&self) -> io::Result<Vec<KeyEntry>> {
        let _ = self;
        Ok(Vec::new())
    }

    pub fn exists(&self, name: &KeyName) -> io::Result<bool> {
        Ok(self.vault.read(name)?.is_some())
    }

    pub fn read_secret(&self, name: &KeyName) -> Result<Secret, KeyError> {
        self.vault.read(name)?.ok_or_else(|| Self::not_found(name))
    }

    pub fn probe(&self, secret: &Secret) -> Probe {
        self.prober.probe(secret)
    }

    pub fn save_key(&self, key: NewKey, probe: Option<Probe>, replace: bool) -> Result<(), KeyError> {
        let _ = (key, probe, replace);
        Ok(())
    }

    pub fn rename(&self, old: &KeyName, new: &KeyName) -> Result<bool, KeyError> {
        let _ = (old, new);
        Ok(false)
    }

    pub fn remove(&self, name: &KeyName) -> Result<bool, KeyError> {
        let _ = name;
        Ok(false)
    }

    pub fn default_key(&self) -> io::Result<Option<KeyName>> {
        Ok(self.load()?.default)
    }

    pub fn set_default(&self, name: Option<&KeyName>) -> Result<(), KeyError> {
        let _ = name;
        Ok(())
    }

    pub fn set_expiry(&self, name: &KeyName, expires: Option<Date>) -> Result<(), KeyError> {
        let _ = (name, expires);
        Ok(())
    }

    pub fn record_probe(&self, name: &KeyName, probe: Probe) -> Result<KeyState, KeyError> {
        let _ = (name, probe);
        Ok(KeyState::Unchecked)
    }

    pub fn check(&self, name: &KeyName, max_age: Option<u64>) -> CheckResult {
        let _ = (name, max_age);
        Ok((KeyState::Unchecked, None))
    }

    pub fn check_all(&self, max_age: Option<u64>) -> io::Result<Vec<(KeyName, CheckResult)>> {
        let names: Vec<KeyName> = self.load()?.keys.into_keys().collect();
        Ok(names
            .into_iter()
            .map(|name| {
                let result = self.check(&name, max_age);
                (name, result)
            })
            .collect())
    }

    pub fn session_check(&self, name: &KeyName) -> Result<SessionCheck, KeyError> {
        let _ = name;
        Err(KeyError::Io(io::Error::other("not implemented")))
    }

    pub fn claim_reminder(&self, name: &KeyName, stage: Reminder) -> Result<bool, KeyError> {
        let _ = (name, stage);
        Ok(false)
    }

    pub fn release_reminder(&self, name: &KeyName, stage: Reminder) -> Result<(), KeyError> {
        let _ = (name, stage);
        Ok(())
    }

    pub fn import(&self, secret: Secret, name: KeyName, probe: Option<Probe>) -> Result<bool, KeyError> {
        let make_default = self.load()?.default.is_none();
        self.save_key(
            NewKey {
                name,
                secret,
                expires: None,
                make_default,
            },
            probe,
            false,
        )?;
        Ok(make_default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::FixedClock;
    use crate::data::TestDir;
    use crate::keys::probe::FixedProber;
    use crate::keys::vault::MemoryVault;

    struct Fixture {
        vault: MemoryVault,
        prober: FixedProber,
        clock: FixedClock,
        dir: TestDir,
    }

    impl Fixture {
        fn create() -> Self {
            Self {
                vault: MemoryVault::default(),
                prober: FixedProber::returning(Probe::Valid),
                clock: FixedClock::at(Date::new(2026, 12, 8).unwrap()),
                dir: TestDir::create(),
            }
        }

        fn manager(&self) -> KeyManager<'_> {
            KeyManager {
                vault: &self.vault,
                prober: &self.prober,
                clock: &self.clock,
                dir: &self.dir.dir,
            }
        }
    }

    fn name(text: &str) -> KeyName {
        KeyName::parse(text).unwrap()
    }

    fn new_key(key: &str, secret: &str) -> NewKey {
        NewKey {
            name: name(key),
            secret: Secret::from_input(secret).unwrap(),
            expires: None,
            make_default: false,
        }
    }

    #[test]
    fn added_keys_are_listed_with_only_their_tail() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        manager
            .save_key(new_key("school", "gputw_live_aaaa1111"), Some(Probe::Valid), false)
            .unwrap();
        manager
            .save_key(new_key("lab", "gputw_live_bbbb2222"), None, false)
            .unwrap();
        let entries = manager.list().unwrap();
        let summary: Vec<(&str, &str, KeyState)> = entries
            .iter()
            .map(|entry| (entry.name.as_str(), entry.tail.as_str(), entry.state))
            .collect();
        assert_eq!(
            summary,
            [("lab", "2222", KeyState::Unchecked), ("school", "1111", KeyState::Valid)]
        );
    }

    #[test]
    fn add_refuses_existing_names_and_rotate_requires_one() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        manager.save_key(new_key("school", "gputw_live_aaaa1111"), None, false).unwrap();
        assert!(matches!(
            manager.save_key(new_key("school", "gputw_live_cccc3333"), None, false),
            Err(KeyError::Exists(_))
        ));
        assert!(matches!(
            manager.save_key(new_key("other", "gputw_live_cccc3333"), None, true),
            Err(KeyError::NotFound(_))
        ));
    }

    #[test]
    fn rotation_replaces_the_key_and_resets_its_history() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        let mut first = new_key("school", "gputw_live_aaaa1111");
        first.expires = Date::parse("2026-12-10");
        first.make_default = true;
        manager.save_key(first, Some(Probe::Rejected), false).unwrap();
        assert!(manager.claim_reminder(&name("school"), Reminder::Days3).unwrap());
        manager
            .save_key(new_key("school", "gputw_live_dddd4444"), Some(Probe::Valid), true)
            .unwrap();
        let file = manager.load().unwrap();
        let record = &file.keys[&name("school")];
        assert_eq!(record.expires, None);
        assert!(record.reminders.is_empty());
        assert_eq!(file.default, Some(name("school")));
        assert_eq!(manager.read_secret(&name("school")).unwrap().tail(), "4444");
    }

    #[test]
    fn rename_moves_the_secret_record_and_default() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        let mut key = new_key("school", "gputw_live_aaaa1111");
        key.make_default = true;
        manager.save_key(key, Some(Probe::Valid), false).unwrap();
        assert!(manager.rename(&name("school"), &name("campus")).unwrap());
        assert!(!manager.exists(&name("school")).unwrap());
        assert_eq!(manager.default_key().unwrap(), Some(name("campus")));
        assert_eq!(manager.list().unwrap()[0].state, KeyState::Valid);
        manager.save_key(new_key("lab", "gputw_live_bbbb2222"), None, false).unwrap();
        assert!(matches!(
            manager.rename(&name("campus"), &name("lab")),
            Err(KeyError::Exists(_))
        ));
    }

    #[test]
    fn removing_the_default_key_clears_the_default() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        let mut key = new_key("school", "gputw_live_aaaa1111");
        key.make_default = true;
        manager.save_key(key, None, false).unwrap();
        assert!(manager.remove(&name("school")).unwrap());
        assert_eq!(manager.default_key().unwrap(), None);
        assert!(matches!(manager.remove(&name("school")), Err(KeyError::NotFound(_))));
        assert!(matches!(
            manager.set_default(Some(&name("school"))),
            Err(KeyError::NotFound(_))
        ));
    }

    #[test]
    fn checks_respect_the_maximum_age() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        manager.save_key(new_key("school", "gputw_live_aaaa1111"), None, false).unwrap();
        assert_eq!(
            manager.check(&name("school"), Some(SESSION_PROBE_AGE)).unwrap(),
            (KeyState::Valid, Some(Probe::Valid))
        );
        assert_eq!(
            manager.check(&name("school"), Some(SESSION_PROBE_AGE)).unwrap(),
            (KeyState::Valid, None)
        );
        fixture.prober.result.set(Probe::Unreachable);
        assert_eq!(
            manager.check(&name("school"), None).unwrap(),
            (KeyState::Valid, Some(Probe::Unreachable))
        );
        fixture.prober.result.set(Probe::Rejected);
        fixture.clock.now.set(fixture.clock.now.get() + SESSION_PROBE_AGE);
        assert_eq!(
            manager.check(&name("school"), Some(SESSION_PROBE_AGE)).unwrap().0,
            KeyState::Rejected
        );
        assert_eq!(fixture.prober.calls.get(), 3);
    }

    #[test]
    fn reminders_are_claimed_once_and_released_when_undelivered() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        let school = name("school");
        let mut key = new_key("school", "gputw_live_aaaa1111");
        key.expires = Date::parse("2026-12-11");
        manager.save_key(key, Some(Probe::Valid), false).unwrap();
        let first = manager.session_check(&school).unwrap();
        assert_eq!(first.state, KeyState::Expiring(3));
        assert_eq!(first.reminder, Some(Reminder::Days3));
        assert_eq!(first.expires, Date::parse("2026-12-11"));
        // Checking alone records nothing; only the connection that shows the notice claims it.
        assert_eq!(manager.session_check(&school).unwrap().reminder, Some(Reminder::Days3));
        assert!(manager.claim_reminder(&school, Reminder::Days3).unwrap());
        assert!(!manager.claim_reminder(&school, Reminder::Days3).unwrap());
        assert_eq!(manager.session_check(&school).unwrap().reminder, None);
        manager.release_reminder(&school, Reminder::Days3).unwrap();
        assert_eq!(manager.session_check(&school).unwrap().reminder, Some(Reminder::Days3));
    }

    #[test]
    fn keys_missing_from_credential_manager_disappear() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        manager.save_key(new_key("school", "gputw_live_aaaa1111"), None, false).unwrap();
        manager.save_key(new_key("lab", "gputw_live_bbbb2222"), None, false).unwrap();
        manager.set_default(Some(&name("school"))).unwrap();
        fixture.vault.keys.borrow_mut().remove(&name("school"));
        let names: Vec<KeyName> = manager.list().unwrap().into_iter().map(|entry| entry.name).collect();
        assert_eq!(names, [name("lab")]);
        assert_eq!(manager.default_key().unwrap(), None);
        assert_eq!(KeyFile::load(&fixture.dir.dir).default, None);
    }

    #[test]
    fn empty_credential_manager_does_not_rewrite_keys_json() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        let mut key = new_key("school", "gputw_live_aaaa1111");
        key.make_default = true;
        key.expires = Date::parse("2027-01-31");
        manager.save_key(key, Some(Probe::Valid), false).unwrap();
        let saved = std::mem::take(&mut *fixture.vault.keys.borrow_mut());
        assert!(manager.list().unwrap().is_empty());
        assert_eq!(manager.default_key().unwrap(), None);
        *fixture.vault.keys.borrow_mut() = saved;
        assert_eq!(manager.default_key().unwrap(), Some(name("school")));
        assert_eq!(manager.list().unwrap()[0].expires, Date::parse("2027-01-31"));
    }

    #[test]
    fn import_becomes_the_default_only_when_none_is_set() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        let secret = Secret::from_input("gputw_live_eeee5555").unwrap();
        assert!(manager.import(secret, name("imported"), None).unwrap());
        let other = Secret::from_input("gputw_live_ffff6666").unwrap();
        assert!(!manager.import(other, name("second"), None).unwrap());
    }

    #[test]
    fn unavailable_vault_is_reported_in_plain_words() {
        let fixture = Fixture::create();
        fixture.vault.unavailable.set(true);
        let error = fixture.manager().read_secret(&name("school")).unwrap_err();
        assert_eq!(error.to_string(), t().vault_unavailable);
    }
}
```

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml manager`
Expected: 除了 `unavailable_vault_is_reported_in_plain_words`，其餘測試 FAIL。

- [ ] **Step 3: 實作**

把 `list`、`save_key`、`rename`、`remove`、`set_default`、`set_expiry`、`record_probe`、`check`、`session_check`、`claim_reminder`、`release_reminder` 換成（會修改 `keys.json` 的方法一律經過 `update`；`check` 在鎖外探測，只在 `record_probe` 寫回時取鎖）：

```rust
    pub fn list(&self) -> io::Result<Vec<KeyEntry>> {
        let file = self.load()?;
        let today = self.clock.today();
        file.keys
            .iter()
            .map(|(name, record)| {
                let tail = self
                    .vault
                    .read(name)?
                    .map(|secret| secret.tail())
                    .unwrap_or_default();
                Ok(KeyEntry {
                    name: name.clone(),
                    is_default: file.default.as_ref() == Some(name),
                    tail,
                    expires: record.expires,
                    state: status::state(record, today),
                    checked_at: record.checked_at,
                })
            })
            .collect()
    }
```

```rust
    pub fn save_key(&self, key: NewKey, probe: Option<Probe>, replace: bool) -> Result<(), KeyError> {
        self.update(|file| {
            let exists = self.exists(&key.name)?;
            if exists && !replace {
                return Err(KeyError::Exists(key.name.clone()));
            }
            if !exists && replace {
                return Err(KeyError::NotFound(key.name.clone()));
            }
            self.vault.write(&key.name, &key.secret)?;
            let verdict = probe.and_then(Probe::verdict);
            file.keys.insert(
                key.name.clone(),
                KeyRecord {
                    expires: key.expires,
                    checked_at: verdict.map(|_| self.clock.now()),
                    verdict,
                    reminders: Vec::new(),
                },
            );
            if key.make_default {
                file.default = Some(key.name.clone());
            }
            Ok(())
        })
    }

    pub fn rename(&self, old: &KeyName, new: &KeyName) -> Result<bool, KeyError> {
        self.update(|file| {
            if self.exists(new)? {
                return Err(KeyError::Exists(new.clone()));
            }
            let secret = self.read_secret(old)?;
            self.vault.write(new, &secret)?;
            self.vault.delete(old)?;
            let record = file.keys.remove(old).unwrap_or_default();
            file.keys.insert(new.clone(), record);
            let was_default = file.default.as_ref() == Some(old);
            if was_default {
                file.default = Some(new.clone());
            }
            Ok(was_default)
        })
    }

    pub fn remove(&self, name: &KeyName) -> Result<bool, KeyError> {
        self.update(|file| {
            if !self.vault.delete(name)? {
                return Err(Self::not_found(name));
            }
            file.keys.remove(name);
            let was_default = file.default.as_ref() == Some(name);
            if was_default {
                file.default = None;
            }
            Ok(was_default)
        })
    }
```

```rust
    pub fn set_default(&self, name: Option<&KeyName>) -> Result<(), KeyError> {
        self.update(|file| {
            if let Some(name) = name {
                if !file.keys.contains_key(name) {
                    return Err(Self::not_found(name));
                }
            }
            file.default = name.cloned();
            Ok(())
        })
    }

    pub fn set_expiry(&self, name: &KeyName, expires: Option<Date>) -> Result<(), KeyError> {
        self.update(|file| {
            let record = file.keys.get_mut(name).ok_or_else(|| Self::not_found(name))?;
            record.expires = expires;
            record.reminders.clear();
            Ok(())
        })
    }

    pub fn record_probe(&self, name: &KeyName, probe: Probe) -> Result<KeyState, KeyError> {
        self.update(|file| {
            let record = file.keys.get_mut(name).ok_or_else(|| Self::not_found(name))?;
            if let Some(verdict) = probe.verdict() {
                record.verdict = Some(verdict);
                record.checked_at = Some(self.clock.now());
            }
            Ok(status::state(record, self.clock.today()))
        })
    }

    pub fn check(&self, name: &KeyName, max_age: Option<u64>) -> CheckResult {
        let file = self.load()?;
        let record = file.keys.get(name).ok_or_else(|| Self::not_found(name))?;
        let due = max_age.is_none_or(|age| status::probe_due(record, self.clock.now(), age));
        if !due {
            return Ok((status::state(record, self.clock.today()), None));
        }
        let secret = self.read_secret(name)?;
        let probe = self.prober.probe(&secret);
        Ok((self.record_probe(name, probe)?, Some(probe)))
    }
```

```rust
    /// Computes the state and any due reminder. Nothing is recorded here: the connection
    /// that shows the notice calls `claim_reminder`, and `release_reminder` if it could not.
    pub fn session_check(&self, name: &KeyName) -> Result<SessionCheck, KeyError> {
        let (state, probed) = self.check(name, Some(SESSION_PROBE_AGE))?;
        let file = self.load()?;
        let record = file.keys.get(name).ok_or_else(|| Self::not_found(name))?;
        Ok(SessionCheck {
            state,
            reminder: status::due_reminder(record, self.clock.today()),
            probed,
            expires: record.expires,
        })
    }

    /// Several connections can start together; the lock makes exactly one of them claim
    /// each reminder, so each reminder is shown once.
    pub fn claim_reminder(&self, name: &KeyName, stage: Reminder) -> Result<bool, KeyError> {
        self.update(|file| {
            let record = file.keys.get_mut(name).ok_or_else(|| Self::not_found(name))?;
            if record.reminders.contains(&stage) {
                return Ok(false);
            }
            record.reminders.push(stage);
            Ok(true)
        })
    }

    pub fn release_reminder(&self, name: &KeyName, stage: Reminder) -> Result<(), KeyError> {
        self.update(|file| {
            if let Some(record) = file.keys.get_mut(name) {
                record.reminders.retain(|recorded| *recorded != stage);
            }
            Ok(())
        })
    }
```

- [ ] **Step 4: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml manager`
Expected: 11 個測試 PASS。

- [ ] **Step 5: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先 fmt）。

```powershell
git add tray/src/keys/mod.rs tray/src/keys/manager.rs tray/src/text.rs
git commit -m "Add, rotate, rename, remove and check named keys" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 12: 使用者環境變數與 `--stdio` 金鑰選用順序

**Files:**
- Modify: `tray/src/keys/mod.rs`, `tray/src/text.rs`, `tray/src/session.rs`
- Create: `tray/src/keys/legacy.rs`, `tray/src/keys/resolve.rs`

**Interfaces:**
- Consumes: `Secret`、`zero_wide`、`Vault`、`KeyName`、`wide`、`text::{t, fill, Text}`。
- Produces:
  - `gputw_mcp::keys::legacy::LegacyEnv` trait：`read(&self) -> Option<Secret>`、`remove(&self) -> io::Result<()>`。`legacy::UserEnvironment`（unit struct）實作它：讀 `HKCU\Environment` 的 `GPUTW_API_KEY`（展開 `REG_EXPAND_SZ`），刪除後廣播 `WM_SETTINGCHANGE("Environment")`。
  - 測試專用：`legacy::FakeLegacy`（`Default`；欄位 `pub value: RefCell<Option<String>>`）。
  - `gputw_mcp::keys::resolve::VARIABLE = "GPUTW_API_KEY"`。
  - `resolve::KeySource { Flag, ClientEnv, Default, Registry, Unset }`（`Copy`）：`as_str(self)`（`flag`、`client-env`、`default`、`registry`、`none`）、`parse(text: &str) -> Option<KeySource>`、`label(self, text: &Text) -> &'static str`。
  - `resolve::Resolution { pub source: KeySource, pub name: Option<KeyName>, pub secret: Option<Secret> }`。
  - `resolve::ResolveError { Missing(KeyName), Unreadable(KeyName, io::Error) }`：`Display`（本地化，含修正方式）。
  - `resolve::resolve(flag: Option<&KeyName>, client_env: Option<Secret>, default: Option<&KeyName>, vault: &dyn Vault, legacy: &dyn LegacyEnv) -> Result<Resolution, ResolveError>`。`client_env` 與 `legacy.read()` 相同時視為從使用者環境變數繼承而來（Windows 會把 `HKCU\Environment` 交給使用者啟動的每個程式），略過 `ClientEnv`，繼續看預設金鑰、再看 `Registry`。
  - `resolve::client_env() -> Option<Secret>`（本行程的 `GPUTW_API_KEY`）。
  - 新字串：`source_flag`、`source_client_env`、`source_default`、`source_registry`、`source_none`、`key_missing_refuse`、`key_unreadable_refuse`。

- [ ] **Step 1: 寫測試**

在 `tray/src/keys/mod.rs` 加入 `pub mod legacy;` 與 `pub mod resolve;`。在 `tray/src/text.rs` 的 `texts!` 最後加入：

```rust
    source_flag: "--key 參數", "--key argument";
    source_client_env: "用戶端的 GPUTW_API_KEY", "GPUTW_API_KEY from the client";
    source_default: "預設金鑰", "Default key";
    source_registry: "使用者環境變數 GPUTW_API_KEY", "GPUTW_API_KEY user variable";
    source_none: "無（只能查詢公開目錄）", "None (public catalog only)";
    key_missing_refuse: "找不到具名金鑰「{name}」，連線沒有啟動。請執行 gputw-mcp-cli key add {name} 新增這支金鑰，再重新連線。若 MCP 用戶端在沙箱中以另一個帳號啟動本程式，它看不到你的金鑰，請改在用戶端設定 GPUTW_API_KEY。", "Named key “{name}” was not found, so the connection did not start. Run gputw-mcp-cli key add {name} to add it, then reconnect. If the MCP client starts this program in a sandbox under another account, it cannot see your keys; set GPUTW_API_KEY in the client instead.";
    key_unreadable_refuse: "無法從 Windows 認證管理員讀取金鑰「{name}」（{error}），連線沒有啟動。若 MCP 用戶端在沙箱中啟動本程式，請改在用戶端設定 GPUTW_API_KEY。", "Could not read key “{name}” from Windows Credential Manager ({error}), so the connection did not start. If the MCP client starts this program in a sandbox, set GPUTW_API_KEY in the client instead.";
```

建立 `tray/src/keys/legacy.rs`：

```rust
//! `GPUTW_API_KEY` in the user environment (`HKCU\Environment`), the original fallback.

use crate::keys::secret::{zero_wide, Secret};
use crate::win::wide;
use std::io;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, LPARAM};
use windows_sys::Win32::System::Registry::{
    RegDeleteKeyValueW, RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
};

const ENVIRONMENT: &str = "Environment";
const VARIABLE: &str = "GPUTW_API_KEY";

pub trait LegacyEnv {
    fn read(&self) -> Option<Secret>;
    fn remove(&self) -> io::Result<()>;
}

pub struct UserEnvironment;

impl LegacyEnv for UserEnvironment {
    fn read(&self) -> Option<Secret> {
        let subkey = wide(ENVIRONMENT);
        let name = wide(VARIABLE);
        let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ;
        let mut size = 0;
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                name.as_ptr(),
                flags,
                null_mut(),
                null_mut(),
                &mut size,
            )
        };
        if status != ERROR_SUCCESS || size < 2 {
            return None;
        }
        let mut value = vec![0u16; (size as usize).div_ceil(2)];
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                name.as_ptr(),
                flags,
                null_mut(),
                value.as_mut_ptr().cast(),
                &mut size,
            )
        };
        let text = if status == ERROR_SUCCESS {
            let end = value.iter().position(|&unit| unit == 0).unwrap_or(value.len());
            String::from_utf16(&value[..end]).ok()
        } else {
            None
        };
        zero_wide(&mut value);
        Secret::new(text?)
    }

    fn remove(&self) -> io::Result<()> {
        let subkey = wide(ENVIRONMENT);
        let name = wide(VARIABLE);
        let status = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, subkey.as_ptr(), name.as_ptr()) };
        if status != ERROR_SUCCESS && status != ERROR_FILE_NOT_FOUND {
            return Err(io::Error::from_raw_os_error(status as i32));
        }
        let mut result = 0;
        unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                0,
                subkey.as_ptr() as LPARAM,
                SMTO_ABORTIFHUNG,
                5_000,
                &mut result,
            )
        };
        Ok(())
    }
}

#[cfg(test)]
#[derive(Default)]
pub struct FakeLegacy {
    pub value: std::cell::RefCell<Option<String>>,
}

#[cfg(test)]
impl LegacyEnv for FakeLegacy {
    fn read(&self) -> Option<Secret> {
        self.value.borrow().clone().and_then(Secret::new)
    }

    fn remove(&self) -> io::Result<()> {
        self.value.borrow_mut().take();
        Ok(())
    }
}
```

建立 `tray/src/keys/resolve.rs`：

```rust
//! Which key a `--stdio` connection uses.

use crate::keys::legacy::LegacyEnv;
use crate::keys::name::KeyName;
use crate::keys::secret::Secret;
use crate::keys::vault::Vault;
use crate::text::{fill, t, Text};
use std::env;
use std::fmt;
use std::io;

pub const VARIABLE: &str = "GPUTW_API_KEY";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeySource {
    Flag,
    ClientEnv,
    Default,
    Registry,
    Unset,
}

impl KeySource {
    const ALL: [KeySource; 5] = [
        KeySource::Flag,
        KeySource::ClientEnv,
        KeySource::Default,
        KeySource::Registry,
        KeySource::Unset,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            KeySource::Flag => "flag",
            KeySource::ClientEnv => "client-env",
            KeySource::Default => "default",
            KeySource::Registry => "registry",
            KeySource::Unset => "none",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|source| source.as_str() == text)
    }

    pub fn label(self, text: &Text) -> &'static str {
        match self {
            KeySource::Flag => text.source_flag,
            KeySource::ClientEnv => text.source_client_env,
            KeySource::Default => text.source_default,
            KeySource::Registry => text.source_registry,
            KeySource::Unset => text.source_none,
        }
    }
}

pub struct Resolution {
    pub source: KeySource,
    pub name: Option<KeyName>,
    pub secret: Option<Secret>,
}

#[derive(Debug)]
pub enum ResolveError {
    Missing(KeyName),
    Unreadable(KeyName, io::Error),
}

impl fmt::Display for ResolveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = t();
        let message = match self {
            ResolveError::Missing(name) => {
                fill(text.key_missing_refuse, &[("name", name.as_str())])
            }
            ResolveError::Unreadable(name, error) => fill(
                text.key_unreadable_refuse,
                &[("name", name.as_str()), ("error", &error.to_string())],
            ),
        };
        formatter.write_str(&message)
    }
}

impl std::error::Error for ResolveError {}

pub fn resolve(
    flag: Option<&KeyName>,
    client_env: Option<Secret>,
    default: Option<&KeyName>,
    vault: &dyn Vault,
    legacy: &dyn LegacyEnv,
) -> Result<Resolution, ResolveError> {
    let _ = (flag, client_env, default, vault, legacy);
    Ok(Resolution {
        source: KeySource::Unset,
        name: None,
        secret: None,
    })
}

pub fn client_env() -> Option<Secret> {
    env::var_os(VARIABLE).and_then(Secret::from_env)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::legacy::FakeLegacy;
    use crate::keys::vault::MemoryVault;

    fn name(text: &str) -> KeyName {
        KeyName::parse(text).unwrap()
    }

    fn secret(text: &str) -> Option<Secret> {
        Secret::from_input(text)
    }

    fn legacy(value: Option<&str>) -> FakeLegacy {
        let fake = FakeLegacy::default();
        *fake.value.borrow_mut() = value.map(str::to_owned);
        fake
    }

    fn summary(resolution: &Resolution) -> (KeySource, Option<&str>, Option<String>) {
        (
            resolution.source,
            resolution.name.as_ref().map(KeyName::as_str),
            resolution.secret.as_ref().map(Secret::tail),
        )
    }

    #[test]
    fn named_key_wins_over_everything() {
        let vault = MemoryVault::with(&[("school", "gputw_live_flag1111"), ("main", "gputw_live_dflt2222")]);
        let resolution = resolve(
            Some(&name("school")),
            secret("gputw_live_envv3333"),
            Some(&name("main")),
            &vault,
            &legacy(Some("gputw_live_regg4444")),
        )
        .unwrap();
        assert_eq!(summary(&resolution), (KeySource::Flag, Some("school"), Some("1111".into())));
    }

    #[test]
    fn missing_named_key_refuses_instead_of_falling_back() {
        let vault = MemoryVault::with(&[("main", "gputw_live_dflt2222")]);
        let error = resolve(
            Some(&name("school")),
            secret("gputw_live_envv3333"),
            Some(&name("main")),
            &vault,
            &legacy(None),
        )
        .err()
        .unwrap();
        assert!(matches!(error, ResolveError::Missing(ref missing) if missing.as_str() == "school"));
        assert!(error.to_string().contains("gputw-mcp-cli key add school"));
        vault.unavailable.set(true);
        assert!(matches!(
            resolve(Some(&name("main")), None, None, &vault, &legacy(None)),
            Err(ResolveError::Unreadable(..))
        ));
    }

    #[test]
    fn client_environment_comes_before_the_default_key() {
        let vault = MemoryVault::with(&[("main", "gputw_live_dflt2222")]);
        let resolution =
            resolve(None, secret("gputw_live_envv3333"), Some(&name("main")), &vault, &legacy(None)).unwrap();
        assert_eq!(summary(&resolution), (KeySource::ClientEnv, None, Some("3333".into())));
    }

    #[test]
    fn inherited_user_variable_does_not_hide_the_default_key() {
        // Windows hands HKCU\Environment to every program the user starts, so a client
        // GPUTW_API_KEY equal to the user variable was inherited, not set by the client.
        let vault = MemoryVault::with(&[("main", "gputw_live_dflt2222")]);
        let resolution = resolve(
            None,
            secret("gputw_live_regg4444"),
            Some(&name("main")),
            &vault,
            &legacy(Some("gputw_live_regg4444")),
        )
        .unwrap();
        assert_eq!(summary(&resolution), (KeySource::Default, Some("main"), Some("2222".into())));
        let resolution =
            resolve(None, secret("gputw_live_regg4444"), None, &vault, &legacy(Some("gputw_live_regg4444"))).unwrap();
        assert_eq!(summary(&resolution), (KeySource::Registry, None, Some("4444".into())));
    }

    #[test]
    fn client_value_different_from_the_user_variable_stays_client_env() {
        let vault = MemoryVault::with(&[("main", "gputw_live_dflt2222")]);
        let resolution = resolve(
            None,
            secret("gputw_live_envv3333"),
            Some(&name("main")),
            &vault,
            &legacy(Some("gputw_live_regg4444")),
        )
        .unwrap();
        assert_eq!(summary(&resolution), (KeySource::ClientEnv, None, Some("3333".into())));
    }

    #[test]
    fn default_key_comes_before_the_user_environment() {
        let vault = MemoryVault::with(&[("main", "gputw_live_dflt2222")]);
        let resolution =
            resolve(None, None, Some(&name("main")), &vault, &legacy(Some("gputw_live_regg4444"))).unwrap();
        assert_eq!(summary(&resolution), (KeySource::Default, Some("main"), Some("2222".into())));
    }

    #[test]
    fn unreadable_default_falls_back_to_the_user_environment() {
        let vault = MemoryVault::with(&[("main", "gputw_live_dflt2222")]);
        vault.unavailable.set(true);
        let resolution =
            resolve(None, None, Some(&name("main")), &vault, &legacy(Some("gputw_live_regg4444"))).unwrap();
        assert_eq!(summary(&resolution), (KeySource::Registry, None, Some("4444".into())));
    }

    #[test]
    fn nothing_configured_starts_without_a_key() {
        let vault = MemoryVault::default();
        let resolution = resolve(None, None, None, &vault, &legacy(None)).unwrap();
        assert_eq!(summary(&resolution), (KeySource::Unset, None, None));
    }

    #[test]
    fn sources_round_trip_through_text() {
        for source in KeySource::ALL {
            assert_eq!(KeySource::parse(source.as_str()), Some(source));
        }
    }
}
```

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml resolve`
Expected: 除了 `nothing_configured_starts_without_a_key` 與 `sources_round_trip_through_text`，其餘 FAIL。

- [ ] **Step 3: 實作 `resolve`**

```rust
pub fn resolve(
    flag: Option<&KeyName>,
    client_env: Option<Secret>,
    default: Option<&KeyName>,
    vault: &dyn Vault,
    legacy: &dyn LegacyEnv,
) -> Result<Resolution, ResolveError> {
    if let Some(name) = flag {
        return match vault.read(name) {
            Ok(Some(secret)) => Ok(Resolution {
                source: KeySource::Flag,
                name: Some(name.clone()),
                secret: Some(secret),
            }),
            Ok(None) => Err(ResolveError::Missing(name.clone())),
            Err(error) => Err(ResolveError::Unreadable(name.clone(), error)),
        };
    }
    if let Some(secret) = client_env {
        // Every program the user starts inherits HKCU\Environment, so a value equal to the
        // user variable came from there, not from the client. Skip it so the default key
        // still wins; both copies are zeroed when they drop.
        let inherited = legacy
            .read()
            .is_some_and(|stored| stored.expose() == secret.expose());
        if !inherited {
            return Ok(Resolution {
                source: KeySource::ClientEnv,
                name: None,
                secret: Some(secret),
            });
        }
    }
    if let Some(name) = default {
        if let Ok(Some(secret)) = vault.read(name) {
            return Ok(Resolution {
                source: KeySource::Default,
                name: Some(name.clone()),
                secret: Some(secret),
            });
        }
    }
    let secret = legacy.read();
    Ok(Resolution {
        source: if secret.is_some() {
            KeySource::Registry
        } else {
            KeySource::Unset
        },
        name: None,
        secret,
    })
}
```

- [ ] **Step 4: `Worker` 改用 `UserEnvironment`**

在 `tray/src/session.rs`：

1. 刪除整個 `fn user_key`。
2. import 區刪除 `use std::ffi::OsString;`、`use std::os::windows::ffi::OsStringExt;`、`use windows_sys::Win32::System::Registry::*;`，把 `use std::ptr::{null, null_mut};` 改成 `use std::ptr::null;`，並加入 `use crate::keys::legacy::{LegacyEnv, UserEnvironment};`。
3. 在 `Worker::start` 裡把

```rust
        if env::var_os("GPUTW_API_KEY").is_none_or(|value| value.is_empty()) {
            if let Some(key) = user_key() {
                command.env("GPUTW_API_KEY", key);
            }
        }
```

換成

```rust
        if env::var_os("GPUTW_API_KEY").is_none_or(|value| value.is_empty()) {
            if let Some(key) = UserEnvironment.read() {
                command.env("GPUTW_API_KEY", key.expose());
            }
        }
```

（Task 15 會改成完整的選用順序。）

- [ ] **Step 5: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml`
Expected: 全部 PASS（`resolve` 9 個）。

- [ ] **Step 6: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先 fmt）。

```powershell
git add tray/src/keys/mod.rs tray/src/keys/legacy.rs tray/src/keys/resolve.rs tray/src/text.rs tray/src/session.rs
git commit -m "Resolve the key for a connection in the documented order" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 13: 連線登記

**Files:**
- Modify: `tray/Cargo.toml`（feature `Win32_System_Diagnostics_ToolHelp`）, `tray/src/lib.rs`
- Create: `tray/src/connections.rs`

**Interfaces:**
- Consumes: `instance::current`、`KeyName`、`KeySource`、`wide`。
- Produces:
  - `gputw_mcp::connections::Connection { pub pid: u32, pub created: u64, pub client: String, pub key: Option<KeyName>, pub source: KeySource }`（`Clone`, `Debug`, `PartialEq`, `Eq`；`created` 是行程建立時間的 FILETIME 值）。
  - `connections::base_path(instance: Option<&str>) -> String`、`entry_name(pid: u32, created: u64) -> String`、`parse_entry(name: &str) -> Option<(u32, u64)>`。
  - `connections::is_bidi_control(c: char) -> bool`、`connections::sanitize(text: &str) -> String`（去除控制字元與雙向文字字元，最多 64 字元）。
  - `connections::count_for(connections: &[Connection], name: &KeyName) -> usize`。
  - `connections::Registration`（`Drop` 時刪除機碼）、`connections::register(key: Option<&KeyName>, source: KeySource) -> io::Result<Registration>`、`connections::list() -> io::Result<Vec<Connection>>`（驗證 PID 與建立時間，清掉已結束的項目，依建立時間排序）。
  - `connections::live_process_created(pid: u32) -> Option<u64>`。

- [ ] **Step 1: 寫測試**

在 `tray/Cargo.toml` feature 清單加入 `"Win32_System_Diagnostics_ToolHelp"`；在 `tray/src/lib.rs` 加入 `pub mod connections;`。建立 `tray/src/connections.rs`：

```rust
//! Volatile registry entries that list the running `--stdio` connections. No secrets.

use crate::instance;
use crate::keys::name::KeyName;
use crate::keys::resolve::KeySource;
use crate::win::wide;
use std::io;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, FILETIME, INVALID_HANDLE_VALUE,
    WAIT_TIMEOUT, WIN32_ERROR,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
    TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteKeyW, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW,
    RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_OPEN_CREATE_OPTIONS,
    REG_OPTION_NON_VOLATILE, REG_OPTION_VOLATILE, REG_SZ, RRF_RT_REG_SZ,
};
use windows_sys::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, WaitForSingleObject, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE,
};

const ROOT: &str = r"Software\GPUtw-MCP";
const MAX_TEXT: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connection {
    pub pid: u32,
    pub created: u64,
    pub client: String,
    pub key: Option<KeyName>,
    pub source: KeySource,
}

pub fn base_path(instance: Option<&str>) -> String {
    match instance {
        Some(name) => format!(r"{ROOT}\Instances\{name}\Connections"),
        None => format!(r"{ROOT}\Connections"),
    }
}

pub fn entry_name(pid: u32, created: u64) -> String {
    format!("{pid}-{created}")
}

pub fn parse_entry(name: &str) -> Option<(u32, u64)> {
    let _ = name;
    None
}

pub fn is_bidi_control(c: char) -> bool {
    matches!(
        c,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

pub fn sanitize(text: &str) -> String {
    let _ = MAX_TEXT;
    text.to_owned()
}

pub fn count_for(connections: &[Connection], name: &KeyName) -> usize {
    connections
        .iter()
        .filter(|connection| connection.key.as_ref() == Some(name))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(text: &str) -> KeyName {
        KeyName::parse(text).unwrap()
    }

    #[test]
    fn paths_carry_the_test_group() {
        assert_eq!(base_path(None), r"Software\GPUtw-MCP\Connections");
        assert_eq!(base_path(Some("t1")), r"Software\GPUtw-MCP\Instances\t1\Connections");
    }

    #[test]
    fn entry_names_round_trip_and_reject_junk() {
        assert_eq!(parse_entry(&entry_name(42, 133_000_000_000_000_000)), Some((42, 133_000_000_000_000_000)));
        for junk in ["12", "a-1", "1-", "-1", "+1-2", "1-+2", "1-2-3"] {
            assert_eq!(parse_entry(junk), None, "{junk}");
        }
    }

    #[test]
    fn text_from_the_registry_is_sanitized() {
        assert_eq!(sanitize("co\u{202E}dex\n.exe\t"), "codex.exe");
        assert_eq!(sanitize(&"a".repeat(80)).len(), 64);
    }

    #[test]
    fn connections_are_counted_per_key() {
        let connection = |key: Option<&str>| Connection {
            pid: 1,
            created: 1,
            client: "codex.exe".into(),
            key: key.map(name),
            source: KeySource::Flag,
        };
        let all = [connection(Some("school")), connection(Some("school")), connection(None)];
        assert_eq!(count_for(&all, &name("school")), 2);
        assert_eq!(count_for(&all, &name("lab")), 0);
    }

    #[test]
    fn registrations_are_listed_until_dropped() {
        let group = format!(r"{ROOT}\Instances\unit-{}-registry", std::process::id());
        let base = format!(r"{group}\Connections");
        let registration = register_at(&base, Some(&name("school")), KeySource::Flag).unwrap();
        let listed = list_at(&base).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].pid, std::process::id());
        assert_eq!(listed[0].key, Some(name("school")));
        assert_eq!(listed[0].source, KeySource::Flag);
        drop(registration);
        assert!(list_at(&base).unwrap().is_empty());
        let group = wide(&group);
        unsafe {
            windows_sys::Win32::System::Registry::RegDeleteTreeW(HKEY_CURRENT_USER, group.as_ptr())
        };
    }
}
```

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml connections`
Expected: 編譯錯誤（`register_at`、`list_at` 不存在）。

- [ ] **Step 3: 實作**

把 `parse_entry` 與 `sanitize` 換成：

```rust
pub fn parse_entry(name: &str) -> Option<(u32, u64)> {
    let (pid, created) = name.split_once('-')?;
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(pid) || !digits(created) {
        return None;
    }
    Some((pid.parse().ok()?, created.parse().ok()?))
}
```

```rust
pub fn sanitize(text: &str) -> String {
    text.chars()
        .filter(|&c| !c.is_control() && !is_bidi_control(c))
        .take(MAX_TEXT)
        .collect()
}
```

在 `count_for` 之後加入：

```rust
struct RegKey(HKEY);

fn check(status: WIN32_ERROR) -> io::Result<()> {
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(status as i32))
    }
}

impl RegKey {
    fn create(parent: HKEY, path: &str, options: REG_OPEN_CREATE_OPTIONS) -> io::Result<Self> {
        let path = wide(path);
        let mut key = null_mut();
        check(unsafe {
            RegCreateKeyExW(
                parent,
                path.as_ptr(),
                0,
                null(),
                options,
                KEY_READ | KEY_WRITE,
                null(),
                &mut key,
                null_mut(),
            )
        })?;
        Ok(Self(key))
    }

    fn open(parent: HKEY, path: &str) -> io::Result<Option<Self>> {
        let path = wide(path);
        let mut key = null_mut();
        match unsafe { RegOpenKeyExW(parent, path.as_ptr(), 0, KEY_READ | KEY_WRITE, &mut key) } {
            ERROR_SUCCESS => Ok(Some(Self(key))),
            ERROR_FILE_NOT_FOUND => Ok(None),
            status => Err(io::Error::from_raw_os_error(status as i32)),
        }
    }

    fn set(&self, name: &str, value: &str) -> io::Result<()> {
        let name = wide(name);
        let value = wide(value);
        check(unsafe {
            RegSetValueExW(
                self.0,
                name.as_ptr(),
                0,
                REG_SZ,
                value.as_ptr().cast(),
                (value.len() * 2) as u32,
            )
        })
    }

    fn subkeys(&self) -> Vec<String> {
        let mut names = Vec::new();
        for index in 0u32.. {
            let mut buffer = [0u16; 256];
            let mut length = buffer.len() as u32;
            let status = unsafe {
                RegEnumKeyExW(
                    self.0,
                    index,
                    buffer.as_mut_ptr(),
                    &mut length,
                    null(),
                    null_mut(),
                    null_mut(),
                    null_mut(),
                )
            };
            if status != ERROR_SUCCESS {
                break;
            }
            names.push(String::from_utf16_lossy(&buffer[..length as usize]));
        }
        names
    }

    fn value(&self, subkey: &str, name: &str) -> String {
        let subkey = wide(subkey);
        let name = wide(name);
        let mut buffer = [0u16; 256];
        let mut size = (buffer.len() * 2) as u32;
        let status = unsafe {
            RegGetValueW(
                self.0,
                subkey.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                null_mut(),
                buffer.as_mut_ptr().cast(),
                &mut size,
            )
        };
        if status != ERROR_SUCCESS {
            return String::new();
        }
        let units = &buffer[..(size as usize / 2).min(buffer.len())];
        let end = units.iter().position(|&unit| unit == 0).unwrap_or(units.len());
        sanitize(&String::from_utf16_lossy(&units[..end]))
    }

    fn delete(&self, subkey: &str) {
        let subkey = wide(subkey);
        unsafe { RegDeleteKeyW(self.0, subkey.as_ptr()) };
    }
}

impl Drop for RegKey {
    fn drop(&mut self) {
        unsafe { RegCloseKey(self.0) };
    }
}

/// Removes this connection's entry when the session ends. Logoff also clears it.
pub struct Registration {
    path: String,
}

impl Drop for Registration {
    fn drop(&mut self) {
        let path = wide(&self.path);
        unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, path.as_ptr()) };
    }
}

pub fn register(key: Option<&KeyName>, source: KeySource) -> io::Result<Registration> {
    register_at(&base_path(instance::current()?.as_deref()), key, source)
}

fn register_at(base: &str, key: Option<&KeyName>, source: KeySource) -> io::Result<Registration> {
    let pid = std::process::id();
    let created = live_process_created(pid).ok_or_else(io::Error::last_os_error)?;
    let parent = RegKey::create(HKEY_CURRENT_USER, base, REG_OPTION_NON_VOLATILE)?;
    let entry = entry_name(pid, created);
    let child = RegKey::create(parent.0, &entry, REG_OPTION_VOLATILE)?;
    child.set("client", &sanitize(&parent_process_name().unwrap_or_default()))?;
    child.set("key", key.map_or("", KeyName::as_str))?;
    child.set("source", source.as_str())?;
    Ok(Registration {
        path: format!(r"{base}\{entry}"),
    })
}

pub fn list() -> io::Result<Vec<Connection>> {
    list_at(&base_path(instance::current()?.as_deref()))
}

fn list_at(base: &str) -> io::Result<Vec<Connection>> {
    let Some(parent) = RegKey::open(HKEY_CURRENT_USER, base)? else {
        return Ok(Vec::new());
    };
    let mut connections = Vec::new();
    for entry in parent.subkeys() {
        let Some((pid, created)) = parse_entry(&entry) else {
            continue;
        };
        if live_process_created(pid) != Some(created) {
            parent.delete(&entry);
            continue;
        }
        connections.push(Connection {
            pid,
            created,
            client: parent.value(&entry, "client"),
            key: KeyName::parse(&parent.value(&entry, "key")),
            source: KeySource::parse(&parent.value(&entry, "source")).unwrap_or(KeySource::Unset),
        });
    }
    connections.sort_by_key(|connection| connection.created);
    Ok(connections)
}

/// The creation time of a process that is still running, so a reused PID does not match.
pub fn live_process_created(pid: u32) -> Option<u64> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, 0, pid);
        if process.is_null() {
            return None;
        }
        let alive = WaitForSingleObject(process, 0) == WAIT_TIMEOUT;
        let mut creation = FILETIME::default();
        let mut exit = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        let read = GetProcessTimes(process, &mut creation, &mut exit, &mut kernel, &mut user) != 0;
        CloseHandle(process);
        (alive && read).then(|| {
            (u64::from(creation.dwHighDateTime) << 32) | u64::from(creation.dwLowDateTime)
        })
    }
}

/// The executable name of the MCP client that started this launcher.
fn parent_process_name() -> Option<String> {
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut processes = Vec::new();
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(snapshot, &mut entry) != 0;
        while more {
            processes.push((entry.th32ProcessID, entry.th32ParentProcessID, entry.szExeFile));
            more = Process32NextW(snapshot, &mut entry) != 0;
        }
        CloseHandle(snapshot);
        let me = std::process::id();
        let parent = processes.iter().find(|process| process.0 == me)?.1;
        let name = processes.iter().find(|process| process.0 == parent)?.2;
        let end = name.iter().position(|&unit| unit == 0).unwrap_or(name.len());
        Some(String::from_utf16_lossy(&name[..end]))
    }
}
```

- [ ] **Step 4: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml connections`
Expected: 5 個測試 PASS（`registrations_are_listed_until_dropped` 會在 `HKCU\Software\GPUtw-MCP\Instances\unit-<pid>-registry` 建立並刪除機碼）。

- [ ] **Step 5: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先 fmt）。

```powershell
git add tray/Cargo.toml tray/src/lib.rs tray/src/connections.rs
git commit -m "Register running connections in volatile registry keys" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 14: 通知、開啟管理視窗、通知區選單的金鑰行與「管理…」

通知一律走「這個測試群組的通知區圖示」：任何行程用 `FindWindowW` 找到圖示視窗（類別 `GPUtwMcpTrayWindow{suffix}`），以 `WM_COPYDATA` 傳送通知，由擁有圖示的行程顯示氣球。沒有圖示時（例如拒絕啟動的第一個連線）才建立暫時圖示顯示。點擊氣球依通知種類開啟官方發行紀錄或管理視窗。

**Files:**
- Modify: `tray/Cargo.toml`（feature `Win32_System_DataExchange`）, `tray/src/lib.rs`, `tray/src/text.rs`, `tray/src/tray.rs`（整檔替換）
- Create: `tray/src/notice.rs`, `tray/src/launch.rs`
- Modify: `tray/src/win.rs`（`window_is_ours`）

**Interfaces:**
- Consumes: `connections::is_bidi_control`、`updates::RELEASE_URL`、`wide`、`text::{t, fill}`。
- Produces:
  - `gputw_mcp::notice::NoticeAction { Nothing, Releases, Manager }`（`Copy`）。
  - `notice::Notice { pub title: String, pub body: String, pub action: NoticeAction, pub warning: bool }`：`encode(&self) -> Vec<u16>`、`decode(units: &[u16]) -> Option<Notice>`。
  - `notice::COPYDATA_ID: usize = 0x4750_5457`、`notice::MAX_NOTICE_BYTES: usize = 4096`。
  - `gputw_mcp::win::window_is_ours(window: HWND) -> bool`（視窗所屬行程與目前行程是同一個使用者 SID）。
  - `notice::deliver(window_class: &str, notice: &Notice) -> bool`（找到的視窗不屬於目前帳號時不傳送）、`notice::show_alone(notice: &Notice, limit: Duration)`。
  - `gputw_mcp::launch::open_url(url: &str)`、`launch::open_manager() -> io::Result<()>`（以 `CreateProcessW` 執行目前執行檔 `--keys`，`bInheritHandles = FALSE`，環境區塊由 `launch::environment_block(variables) -> Vec<u16>` 產生、不含 `GPUTW_API_KEY`，先試 `CREATE_BREAKAWAY_FROM_JOB`）、`launch::act(action: NoticeAction)`。
  - `gputw_mcp::tray::Tray::set_key_line(&self, line: String)`；`pub(crate)` 的 `tray::icon_data`、`tray::show_balloon(window: HWND, notice: &Notice) -> bool`、`tray::small_icon`、`tray::STARTING_ICON`。
  - 新字串：`menu_manage`、`tray_key_named`、`tray_key_named_state`、`tray_key_client_env`、`tray_key_registry`、`tray_key_none`。

- [ ] **Step 1: 寫測試**

在 `tray/Cargo.toml` feature 清單加入 `"Win32_System_DataExchange"`；在 `tray/src/lib.rs` 加入 `pub mod launch;` 與 `pub mod notice;`。在 `tray/src/text.rs` 的 `texts!` 最後加入：

```rust
    menu_manage: "管理…", "Manage…";
    tray_key_named: "金鑰：{name}", "Key: {name}";
    tray_key_named_state: "金鑰：{name}（{state}）", "Key: {name} ({state})";
    tray_key_client_env: "金鑰：用戶端設定的 GPUTW_API_KEY", "Key: GPUTW_API_KEY from the client";
    tray_key_registry: "金鑰：使用者環境變數 GPUTW_API_KEY", "Key: GPUTW_API_KEY user variable";
    tray_key_none: "金鑰：未設定（只能查詢公開目錄）", "Key: none (public catalog only)";
```

建立 `tray/src/notice.rs`：

```rust
//! Balloon notices, shown through this group's notification-area icon.

use crate::connections::is_bidi_control;
use crate::launch;
use crate::tray::{dispatch_messages, icon_data, show_balloon, small_icon, STARTING_ICON};
use crate::win::{wide, window_is_ours};
use std::cell::Cell;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// `dwData` that marks a GPUtw notice in WM_COPYDATA.
pub const COPYDATA_ID: usize = 0x4750_5457;
pub const MAX_NOTICE_BYTES: usize = 4_096;
const NOTICE_MESSAGE: u32 = WM_APP + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeAction {
    Nothing,
    Releases,
    Manager,
}

impl NoticeAction {
    fn code(self) -> u16 {
        match self {
            NoticeAction::Nothing => 0,
            NoticeAction::Releases => 1,
            NoticeAction::Manager => 2,
        }
    }

    fn from_code(code: u16) -> Option<Self> {
        match code {
            0 => Some(NoticeAction::Nothing),
            1 => Some(NoticeAction::Releases),
            2 => Some(NoticeAction::Manager),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub title: String,
    pub body: String,
    pub action: NoticeAction,
    pub warning: bool,
}

impl Notice {
    /// `[action, warning, title…, 0, body…]`, capped at MAX_NOTICE_BYTES.
    pub fn encode(&self) -> Vec<u16> {
        let _ = self;
        Vec::new()
    }

    pub fn decode(units: &[u16]) -> Option<Self> {
        let _ = units;
        None
    }
}

fn clean(text: &str) -> String {
    text.chars()
        .filter(|&c| c == '\n' || !(c.is_control() || is_bidi_control(c)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notices_survive_encoding() {
        let notice = Notice {
            title: "金鑰「school」無效".into(),
            body: "第一行\n第二行".into(),
            action: NoticeAction::Manager,
            warning: true,
        };
        assert_eq!(Notice::decode(&notice.encode()), Some(notice));
    }

    #[test]
    fn decoding_rejects_malformed_data_and_strips_controls() {
        assert_eq!(Notice::decode(&[]), None);
        assert_eq!(Notice::decode(&[9, 0, 65, 0, 66]), None);
        assert_eq!(Notice::decode(&[1, 0, 65, 66]), None);
        let units: Vec<u16> = [2, 0]
            .into_iter()
            .chain("A\u{202E}B\u{7}".encode_utf16())
            .chain([0])
            .chain("C".encode_utf16())
            .collect();
        let notice = Notice::decode(&units).unwrap();
        assert_eq!((notice.title.as_str(), notice.body.as_str()), ("AB", "C"));
    }

    #[test]
    fn long_notices_are_capped() {
        let notice = Notice {
            title: "t".into(),
            body: "b".repeat(5_000),
            action: NoticeAction::Nothing,
            warning: false,
        };
        assert!(notice.encode().len() * 2 <= MAX_NOTICE_BYTES);
    }
}
```

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml notice`
Expected: 編譯錯誤（`tray::icon_data` 等還不是 `pub(crate)`，`launch` 模組不存在）。完成 Step 3 後再跑。

- [ ] **Step 3: 實作 `notice`、`launch` 與通知區**

在 `tray/src/notice.rs` 把 `encode`、`decode` 換成以下內容，並在 `fn clean` 之後加入 `deliver`、`show_alone`、`notice_proc`：

```rust
    pub fn encode(&self) -> Vec<u16> {
        let mut units = vec![self.action.code(), u16::from(self.warning)];
        units.extend(self.title.encode_utf16());
        units.push(0);
        units.extend(self.body.encode_utf16());
        units.truncate(MAX_NOTICE_BYTES / 2);
        units
    }

    pub fn decode(units: &[u16]) -> Option<Self> {
        let (&action, rest) = units.split_first()?;
        let (&warning, rest) = rest.split_first()?;
        let split = rest.iter().position(|&unit| unit == 0)?;
        Some(Self {
            title: clean(&String::from_utf16_lossy(&rest[..split])),
            body: clean(&String::from_utf16_lossy(&rest[split + 1..])),
            action: NoticeAction::from_code(action)?,
            warning: warning != 0,
        })
    }
```

```rust
/// Hands the notice to this group's tray window, which may belong to another session.
pub fn deliver(window_class: &str, notice: &Notice) -> bool {
    let class = wide(window_class);
    let window = unsafe { FindWindowW(class.as_ptr(), null()) };
    // Window classes are not securable: another account on this desktop could register
    // ours and collect key names and states.
    if window.is_null() || !window_is_ours(window) {
        return false;
    }
    let units = notice.encode();
    let copy = COPYDATASTRUCT {
        dwData: COPYDATA_ID,
        cbData: (units.len() * 2) as u32,
        lpData: units.as_ptr().cast_mut().cast(),
    };
    let mut result = 0;
    let sent = unsafe {
        SendMessageTimeoutW(
            window,
            WM_COPYDATA,
            0,
            (&raw const copy) as LPARAM,
            SMTO_ABORTIFHUNG,
            2_000,
            &mut result,
        )
    };
    sent != 0 && result != 0
}

thread_local! {
    static BALLOON_EVENT: Cell<u32> = const { Cell::new(0) };
}

/// Shows a notice with a temporary icon when no tray icon exists, for up to `limit`.
pub fn show_alone(notice: &Notice, limit: Duration) {
    let class = wide("GPUtwMcpNotice");
    let instance = unsafe { GetModuleHandleW(null()) };
    let window = unsafe {
        let definition = WNDCLASSW {
            lpfnWndProc: Some(notice_proc),
            hInstance: instance,
            lpszClassName: class.as_ptr(),
            ..Default::default()
        };
        RegisterClassW(&definition);
        CreateWindowExW(
            0,
            class.as_ptr(),
            class.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        )
    };
    if window.is_null() {
        return;
    }
    let icon = small_icon(instance, STARTING_ICON);
    let mut data = icon_data(window);
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = NOTICE_MESSAGE;
    data.hIcon = icon;
    let tip = wide("GPUtw MCP");
    data.szTip[..tip.len()].copy_from_slice(&tip);
    unsafe {
        if Shell_NotifyIconW(NIM_ADD, &data) != 0 {
            BALLOON_EVENT.with(|event| event.set(0));
            if show_balloon(window, notice) {
                let deadline = Instant::now() + limit;
                loop {
                    let event = BALLOON_EVENT.with(Cell::get);
                    if event == NIN_BALLOONUSERCLICK {
                        launch::act(notice.action);
                        break;
                    }
                    if matches!(event, NIN_BALLOONTIMEOUT | NIN_BALLOONHIDE) {
                        break;
                    }
                    let left = deadline.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        break;
                    }
                    MsgWaitForMultipleObjects(
                        0,
                        null(),
                        0,
                        left.as_millis().max(1) as u32,
                        QS_ALLINPUT,
                    );
                    dispatch_messages();
                }
            }
            Shell_NotifyIconW(NIM_DELETE, &icon_data(window));
        }
        DestroyWindow(window);
        if !icon.is_null() {
            DestroyIcon(icon);
        }
    }
}

unsafe extern "system" fn notice_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == NOTICE_MESSAGE {
        BALLOON_EVENT.with(|event| event.set(lparam as u32 & 0xffff));
        return 0;
    }
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}
```

在 `tray/src/win.rs` 加入 `window_is_ours`，並把需要的名稱併入既有的 `use` 行：`windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION}`、`windows_sys::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId`（`HANDLE`、`EqualSid`、`GetTokenInformation`、`TokenUser`、`PSID`、`TOKEN_QUERY`、`GetCurrentProcess`、`OpenProcessToken`、`size_of_val`、`null_mut` 在 Task 2 已匯入，`HWND` 在 Task 4 已匯入）：

```rust
/// The TOKEN_USER of a process; the user SID pointer is its first field.
fn token_user(process: HANDLE) -> io::Result<[u64; 16]> {
    let mut token = null_mut();
    if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let token = Handle::new(token)?;
    let mut buffer = [0u64; 16];
    let mut length = 0;
    if unsafe {
        GetTokenInformation(
            token.raw(),
            TokenUser,
            buffer.as_mut_ptr().cast(),
            size_of_val(&buffer) as u32,
            &mut length,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(buffer)
}

/// Whether `window` belongs to a process running as this account. Like `shared` for
/// kernel objects: window classes are not securable, so another account on the same
/// desktop could register the class we look for.
pub fn window_is_ours(window: HWND) -> bool {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(window, &mut pid) };
    if pid == 0 {
        return false;
    }
    let Ok(process) = Handle::new(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) })
    else {
        return false;
    };
    let (Ok(theirs), Ok(ours)) = (
        token_user(process.raw()),
        token_user(unsafe { GetCurrentProcess() }),
    ) else {
        return false;
    };
    unsafe { EqualSid(*theirs.as_ptr().cast::<PSID>(), *ours.as_ptr().cast::<PSID>()) != 0 }
}
```

並在 `win.rs` 檔尾加入：

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetDesktopWindow;

    #[test]
    fn only_windows_of_this_account_are_ours() {
        assert!(!window_is_ours(null_mut()));
        // The desktop window belongs to csrss.exe, which runs as SYSTEM.
        assert!(!window_is_ours(unsafe { GetDesktopWindow() }));
    }
}
```

建立 `tray/src/launch.rs`：

```rust
//! Opens the manager window or a fixed web page.

use crate::keys::resolve;
use crate::notice::NoticeAction;
use crate::updates::RELEASE_URL;
use crate::win::wide;
use std::env;
use std::ffi::OsString;
use std::io;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DENIED};
use windows_sys::Win32::System::Threading::{
    CreateProcessW, CREATE_BREAKAWAY_FROM_JOB, CREATE_UNICODE_ENVIRONMENT, PROCESS_INFORMATION,
    STARTUPINFOW,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, SW_SHOWNORMAL};

pub fn open_url(url: &str) {
    unsafe {
        ShellExecuteW(
            null_mut(),
            wide("open").as_ptr(),
            wide(url).as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    };
}

/// A `CreateProcessW` environment block: `NAME=value` entries sorted by name, each ending
/// in NUL, with a final NUL. `GPUTW_API_KEY` (from the MCP client) is left out: the manager
/// never needs it, and it would otherwise sit in another long-lived process and pass on to
/// anything the manager opens. `GPUTW_MCP_INSTANCE` and everything else are kept.
pub fn environment_block(variables: impl IntoIterator<Item = (OsString, OsString)>) -> Vec<u16> {
    let mut kept: Vec<(OsString, OsString)> = variables
        .into_iter()
        .filter(|(name, _)| !name.eq_ignore_ascii_case(resolve::VARIABLE))
        .collect();
    kept.sort_by_key(|(name, _)| name.to_ascii_uppercase());
    let mut block = Vec::new();
    for (name, value) in &kept {
        block.extend(name.encode_wide());
        block.push(u16::from(b'='));
        block.extend(value.encode_wide());
        block.push(0);
    }
    if kept.is_empty() {
        block.push(0);
    }
    block.push(0);
    block
}

/// Starts `gputw-mcp.exe --keys` without inheriting any handle, so the manager never
/// receives this connection's MCP pipes, and without the client's `GPUTW_API_KEY`.
pub fn open_manager() -> io::Result<()> {
    let launcher = env::current_exe()?;
    let application: Vec<u16> = launcher.as_os_str().encode_wide().chain([0]).collect();
    let mut command_line: Vec<u16> = "\""
        .encode_utf16()
        .chain(launcher.as_os_str().encode_wide())
        .chain("\" --keys".encode_utf16())
        .chain([0])
        .collect();
    let startup = STARTUPINFOW {
        cb: size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let environment = environment_block(env::vars_os());
    let mut process = PROCESS_INFORMATION::default();
    let mut create = |flags| unsafe {
        CreateProcessW(
            application.as_ptr(),
            command_line.as_mut_ptr(),
            null(),
            null(),
            0,
            flags,
            environment.as_ptr().cast(),
            null(),
            &startup,
            &mut process,
        )
    };
    // Leave the MCP client's job if it allows that, so closing the client (which may kill
    // its job) does not close the manager window too.
    let mut created = create(CREATE_UNICODE_ENVIRONMENT | CREATE_BREAKAWAY_FROM_JOB);
    if created == 0 && io::Error::last_os_error().raw_os_error() == Some(ERROR_ACCESS_DENIED as i32) {
        created = create(CREATE_UNICODE_ENVIRONMENT);
    }
    if created == 0 {
        return Err(io::Error::last_os_error());
    }
    unsafe {
        AllowSetForegroundWindow(process.dwProcessId);
        CloseHandle(process.hThread);
        CloseHandle(process.hProcess);
    }
    Ok(())
}

pub fn act(action: NoticeAction) {
    match action {
        NoticeAction::Nothing => {}
        NoticeAction::Releases => open_url(RELEASE_URL),
        NoticeAction::Manager => {
            let _ = open_manager();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(name: &str, value: &str) -> (OsString, OsString) {
        (name.into(), value.into())
    }

    #[test]
    fn manager_environment_leaves_out_the_api_key() {
        let block = environment_block([
            pair("PATH", r"C:\Windows"),
            pair("gputw_api_key", "gputw_live_secret1111"),
            pair("GPUTW_MCP_INSTANCE", "test"),
        ]);
        let text = String::from_utf16(&block).unwrap();
        assert_eq!(text, "GPUTW_MCP_INSTANCE=test\0PATH=C:\\Windows\0\0");
        assert_eq!(environment_block([pair("GPUTW_API_KEY", "x")]), [0, 0]);
    }
}
```

把 `tray/src/tray.rs` 整檔換成：

```rust
use crate::launch;
use crate::notice::{Notice, NoticeAction, COPYDATA_ID, MAX_NOTICE_BYTES};
use crate::text::{fill, t};
use crate::updates::{self, Cache, Report, Source, RELEASE_URL};
use crate::win::wide;
use std::cell::{Cell, RefCell};
use std::io;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::slice;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{SetEvent, WaitForSingleObject};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const TRAY_MESSAGE: u32 = WM_APP + 1;
const UPDATE_READY: u32 = WM_APP + 2;
const NIN_KEYSELECT: u32 = NIN_SELECT | NINF_KEY;
const EXIT: usize = 1;
const CHECK_UPDATES: usize = 2;
const RELEASE_NOTES: usize = 3;
const MANAGE: usize = 4;
const MENU_TIMER: usize = 1;
const UPDATE_TIMER: usize = 2;
pub(crate) const STARTING_ICON: u16 = 102;
const CONNECTED_ICON: u16 = 103;

struct CheckResult {
    cache: Cache,
    report: Option<io::Result<Report>>,
}

struct PendingCheck {
    result: Receiver<CheckResult>,
    manual: bool,
}

pub struct Lifetime {
    pub quit: HANDLE,
    pub client_closed: HANDLE,
    pub child: HANDLE,
}

pub struct Tray {
    window: HWND,
    notification: Box<Notification>,
}

struct Notification {
    lifetime: Lifetime,
    icons: [HICON; 2],
    ready: Cell<bool>,
    shown: Cell<Option<bool>>,
    taskbar_created: u32,
    updates_timer_started: Cell<bool>,
    update_check: RefCell<Option<PendingCheck>>,
    key_line: RefCell<String>,
    balloon: Cell<NoticeAction>,
}

impl Tray {
    pub fn new(class_name: &str, lifetime: Lifetime) -> io::Result<Self> {
        let instance = unsafe { GetModuleHandleW(null()) };
        let mut notification = Box::new(Notification {
            lifetime,
            icons: [STARTING_ICON, CONNECTED_ICON].map(|id| small_icon(instance, id)),
            ready: Cell::new(false),
            shown: Cell::new(None),
            taskbar_created: unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) },
            updates_timer_started: Cell::new(false),
            update_check: RefCell::new(None),
            key_line: RefCell::new(String::new()),
            balloon: Cell::new(NoticeAction::Nothing),
        });
        if notification.icons.iter().any(|icon| icon.is_null()) {
            return Err(io::Error::last_os_error());
        }
        let class_name = wide(class_name);
        let window = unsafe {
            let class = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: instance,
                lpszClassName: class_name.as_ptr(),
                ..Default::default()
            };
            if RegisterClassW(&class) == 0 {
                return Err(io::Error::last_os_error());
            }
            CreateWindowExW(
                0,
                class_name.as_ptr(),
                wide("GPUtw MCP").as_ptr(),
                0,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                instance,
                (&mut *notification as *mut Notification).cast(),
            )
        };
        if window.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            window,
            notification,
        })
    }

    pub fn refresh(&self, ready: bool) -> bool {
        self.notification.ready.set(ready);
        let shown = self.notification.render(self.window);
        if shown && ready && !self.notification.updates_timer_started.replace(true) {
            self.notification.begin_check(self.window, false);
            unsafe { SetTimer(self.window, UPDATE_TIMER, updates::TIMER_INTERVAL_MS, None) };
        }
        shown
    }

    /// The grayed menu line that names the key this connection uses.
    pub fn set_key_line(&self, line: String) {
        *self.notification.key_line.borrow_mut() = line;
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.window) };
    }
}

impl Notification {
    fn label(&self) -> &'static str {
        if self.ready.get() {
            t().tray_connected
        } else {
            t().tray_connecting
        }
    }

    fn render(&self, window: HWND) -> bool {
        let ready = self.ready.get();
        if self.shown.get() == Some(ready) {
            return true;
        }
        let mut data = icon_data(window);
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP;
        data.uCallbackMessage = TRAY_MESSAGE;
        data.hIcon = self.icons[usize::from(ready)];
        let tip = wide(&format!("GPUtw · {}", self.label()));
        data.szTip[..tip.len()].copy_from_slice(&tip);
        unsafe {
            let command = if self.shown.get().is_some() {
                NIM_MODIFY
            } else {
                NIM_ADD
            };
            if Shell_NotifyIconW(command, &data) == 0 {
                self.shown.set(None);
                return false;
            }
            if command == NIM_ADD {
                data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
                Shell_NotifyIconW(NIM_SETVERSION, &data);
            }
        }
        self.shown.set(Some(ready));
        true
    }

    fn request_close(&self) {
        unsafe {
            SetEvent(self.lifetime.quit);
            EndMenu();
        }
    }

    fn show(&self, window: HWND, notice: &Notice) -> bool {
        self.balloon.set(notice.action);
        show_balloon(window, notice)
    }

    fn update_notice(&self, window: HWND, title: &str, body: String) -> bool {
        self.show(
            window,
            &Notice {
                title: title.to_owned(),
                body,
                action: NoticeAction::Releases,
                warning: false,
            },
        )
    }

    fn begin_check(&self, window: HWND, manual: bool) {
        if !manual && !updates::automatic_checks_enabled() {
            return;
        }
        let mut pending = self.update_check.borrow_mut();
        if let Some(task) = pending.as_mut() {
            task.manual |= manual;
            return;
        }
        let (sender, result) = mpsc::channel();
        let window_id = window as usize;
        let launch = thread::Builder::new()
            .name("GPUtw upstream check".into())
            .spawn(move || {
                let cache = Cache::load();
                let report = (manual || cache.is_due()).then(updates::check);
                if sender.send(CheckResult { cache, report }).is_ok() {
                    unsafe { PostMessageW(window_id as HWND, UPDATE_READY, 0, 0) };
                }
            });
        if launch.is_ok() {
            *pending = Some(PendingCheck { result, manual });
        } else if manual {
            drop(pending);
            let text = t();
            self.update_notice(window, text.update_check_failed, text.update_try_later.to_owned());
        }
    }

    fn finish_check(&self, window: HWND) {
        let (result, manual) = {
            let mut pending = self.update_check.borrow_mut();
            let Some(task) = pending.as_ref() else {
                return;
            };
            let result = match task.result.try_recv() {
                Ok(result) => Some(result),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => None,
            };
            let manual = task.manual;
            *pending = None;
            (result, manual)
        };
        let Some(CheckResult { mut cache, report }) = result else {
            return;
        };
        let Some(report) = report else {
            if manual {
                self.begin_check(window, true);
            }
            return;
        };
        let text = t();
        match report {
            Ok(report) => {
                let mut notified = false;
                if manual || cache.newly_available(&report) {
                    let title =
                        if report.repo.available().is_some() || report.mcp.available().is_some() {
                            text.update_available
                        } else {
                            text.update_versions
                        };
                    let repo = source_message(text.update_repo_label, "v", &report.repo);
                    let mcp = source_message(text.update_mcp_label, "", &report.mcp);
                    notified = self.update_notice(window, title, format!("{repo}\n{mcp}"));
                }
                cache.record(notified.then_some(&report));
            }
            Err(_) => {
                if manual {
                    self.update_notice(
                        window,
                        text.update_check_failed,
                        text.update_pins_unreadable.to_owned(),
                    );
                }
                cache.record(None);
            }
        }
    }

    fn menu(&self, window: HWND, position: Option<POINT>) {
        let text = t();
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, wide(self.label()).as_ptr());
            let key_line = self.key_line.borrow().clone();
            if !key_line.is_empty() {
                AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, wide(&key_line).as_ptr());
            }
            AppendMenuW(menu, MF_STRING, MANAGE, wide(text.menu_manage).as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(menu, MF_STRING, CHECK_UPDATES, wide(text.menu_check_updates).as_ptr());
            AppendMenuW(menu, MF_STRING, RELEASE_NOTES, wide(text.menu_release_notes).as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(menu, MF_STRING, EXIT, wide(text.menu_exit).as_ptr());
            let point = position.unwrap_or_else(|| {
                let mut point = POINT::default();
                GetCursorPos(&mut point);
                point
            });
            SetForegroundWindow(window);

            // The popup runs its own message loop. Let session shutdown dismiss it.
            if SetTimer(window, MENU_TIMER, 125, None) != 0 {
                let command = TrackPopupMenu(
                    menu,
                    TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
                    point.x,
                    point.y,
                    0,
                    window,
                    null(),
                );
                KillTimer(window, MENU_TIMER);
                match command as usize {
                    CHECK_UPDATES => self.begin_check(window, true),
                    RELEASE_NOTES => launch::open_url(RELEASE_URL),
                    MANAGE => launch::act(NoticeAction::Manager),
                    EXIT => self.request_close(),
                    _ => {}
                }
            }
            PostMessageW(window, WM_NULL, 0, 0);
            DestroyMenu(menu);
        }
    }

    /// WM_COPYDATA from a launcher in this group. The data is copied out before use.
    fn receive(&self, window: HWND, lparam: LPARAM) -> bool {
        let copy = unsafe { &*(lparam as *const COPYDATASTRUCT) };
        let bytes = copy.cbData as usize;
        if copy.dwData != COPYDATA_ID
            || copy.lpData.is_null()
            || bytes > MAX_NOTICE_BYTES
            || !bytes.is_multiple_of(2)
        {
            return false;
        }
        let raw = unsafe { slice::from_raw_parts(copy.lpData.cast::<u8>(), bytes) };
        let units: Vec<u16> = raw
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        Notice::decode(&units).is_some_and(|notice| self.show(window, &notice))
    }
}

impl Drop for Notification {
    fn drop(&mut self) {
        for icon in self.icons.into_iter().filter(|icon| !icon.is_null()) {
            unsafe { DestroyIcon(icon) };
        }
    }
}

pub(crate) fn icon_data(window: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        ..Default::default()
    }
}

fn source_message(label: &str, prefix: &str, source: &Source) -> String {
    let text = t();
    let version = format!("{prefix}{}", source.current);
    match &source.latest {
        Ok(latest) if *latest == source.current => {
            fill(text.update_latest, &[("label", label), ("version", &version)])
        }
        Ok(latest) => fill(
            text.update_newer,
            &[
                ("label", label),
                ("version", &version),
                ("latest", &format!("{prefix}{latest}")),
            ],
        ),
        Err(_) => fill(text.update_unknown, &[("label", label), ("version", &version)]),
    }
}

/// Shows a balloon on an icon that is already registered. Text is cut to the buffer size
/// and always keeps its terminating NUL.
pub(crate) fn show_balloon(window: HWND, notice: &Notice) -> bool {
    let mut data = icon_data(window);
    data.uFlags = NIF_INFO;
    data.dwInfoFlags = if notice.warning {
        NIIF_WARNING
    } else {
        NIIF_INFO
    };
    let title_room = data.szInfoTitle.len() - 1;
    for (target, value) in data.szInfoTitle[..title_room]
        .iter_mut()
        .zip(notice.title.encode_utf16())
    {
        *target = value;
    }
    let body_room = data.szInfo.len() - 1;
    for (target, value) in data.szInfo[..body_room]
        .iter_mut()
        .zip(notice.body.encode_utf16())
    {
        *target = value;
    }
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) != 0 }
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        let create = unsafe { &*(lparam as *const CREATESTRUCTW) };
        unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, create.lpCreateParams as isize) };
    }
    let pointer = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as *const Notification;
    let Some(notification) = (unsafe { pointer.as_ref() }) else {
        return unsafe { DefWindowProcW(window, message, wparam, lparam) };
    };
    match message {
        WM_CLOSE => notification.request_close(),
        WM_COPYDATA => return LRESULT::from(notification.receive(window, lparam)),
        UPDATE_READY => notification.finish_check(window),
        TRAY_MESSAGE => {
            let event = lparam as u32 & 0xffff;
            if event == NIN_BALLOONUSERCLICK {
                launch::act(notification.balloon.replace(NoticeAction::Nothing));
            }
            if matches!(
                event,
                WM_CONTEXTMENU | WM_RBUTTONUP | NIN_SELECT | NIN_KEYSELECT
            ) {
                let position = (event != WM_RBUTTONUP).then_some(POINT {
                    x: i32::from(wparam as i16),
                    y: i32::from((wparam >> 16) as i16),
                });
                notification.menu(window, position);
            }
        }
        WM_TIMER if wparam == MENU_TIMER => {
            let lifetime = &notification.lifetime;
            if [lifetime.quit, lifetime.client_closed, lifetime.child]
                .iter()
                .any(|handle| unsafe { WaitForSingleObject(*handle, 0) == WAIT_OBJECT_0 })
            {
                unsafe { EndMenu() };
            }
        }
        WM_TIMER if wparam == UPDATE_TIMER => notification.begin_check(window, false),
        WM_DESTROY => unsafe {
            KillTimer(window, UPDATE_TIMER);
            Shell_NotifyIconW(NIM_DELETE, &icon_data(window));
        },
        WM_NCDESTROY => {
            unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, 0) };
            return unsafe { DefWindowProcW(window, message, wparam, lparam) };
        }
        _ if message == notification.taskbar_created => {
            notification.shown.set(None);
            notification.render(window);
        }
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    0
}

pub fn dispatch_messages() {
    let mut message = MSG::default();
    unsafe {
        while PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

pub fn show_usage() {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide("請將本程式設為 MCP 用戶端的命令，參數填入 --stdio。\n用戶端連線時會自動顯示 GPUtw 通知圖示。").as_ptr(),
            wide("GPUtw MCP").as_ptr(),
            MB_ICONINFORMATION,
        );
    }
}

pub(crate) fn small_icon(instance: HINSTANCE, resource_id: u16) -> HICON {
    unsafe {
        LoadImageW(
            instance,
            usize::from(resource_id) as *const u16,
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_DEFAULTCOLOR,
        )
    }
}
```

與原檔的差異：`Notification` 多了 `key_line` 與 `balloon`；選單多了金鑰行與「管理…」；所有氣球改走 `show_balloon` 並記住點擊後的動作；`WM_COPYDATA` 接收通知；`open_releases` 改成 `launch::open_url(RELEASE_URL)`；`icon_data`、`show_balloon`、`small_icon`、`STARTING_ICON` 改為 `pub(crate)`。`show_balloon` 一定保留結尾 NUL，原本的實作在文字填滿緩衝區時不會留下 NUL。

- [ ] **Step 4: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml`
Expected: 全部 PASS（`notice` 3 個、`launch` 1 個、`win` 新增 1 個）。

- [ ] **Step 5: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先 fmt）。

```powershell
git add tray/Cargo.toml tray/src/lib.rs tray/src/text.rs tray/src/win.rs tray/src/notice.rs tray/src/launch.rs tray/src/tray.rs
git commit -m "Route key notices through the tray icon and add the Manage menu item" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 15: `--stdio` 使用具名金鑰

`--stdio [--key <名稱>]`：依順序選用金鑰、找不到 `--key` 時拒絕啟動並通知、登記連線、在背景檢查該連線的具名金鑰（到期日與 1 小時一次的探測），結果寫進通知區的金鑰行並發出通知。

**Files:**
- Modify: `tray/src/text.rs`, `tray/src/main.rs`, `tray/src/session.rs`（整檔替換）

**Interfaces:**
- Consumes: `resolve::{resolve, client_env, KeySource, Resolution, ResolveError}`、`UserEnvironment`、`CredentialVault`、`DataDir`、`KeyFile`、`KeyManager`（`session_check`、`claim_reminder`、`release_reminder`）、`SessionCheck`、`SESSION_PROBE_AGE`、`GpuTwProber`、`SystemClock`、`KeyState`、`Reminder`、`connections::register`、`notice::{deliver, show_alone, Notice, NoticeAction}`、`Tray::set_key_line`。
- Produces:
  - `gputw_mcp::session::run(key: Option<KeyName>) -> io::Result<()>`。
  - `session::key_line(source: KeySource, name: Option<&KeyName>, state: Option<KeyState>) -> String`。
  - `session::key_notice(name: &KeyName, check: &SessionCheck) -> Option<Notice>`。
  - `session::refusal_notice(error: &ResolveError) -> Notice`。
  - 新字串：`invalid_key_name`、`notice_key_missing_title`、`notice_key_missing_body`、`notice_vault_title`、`notice_vault_body`、`notice_key_rejected_title`、`notice_key_rejected_body`、`notice_key_expired_title`、`notice_key_expired_body`、`notice_key_expiring_title`、`notice_key_expiring_body`、`notice_key_today_title`、`notice_key_today_body`。

- [ ] **Step 1: 寫測試**

在 `tray/src/text.rs` 的 `texts!` 最後加入：

```rust
    invalid_key_name: "金鑰名稱只能用小寫英文字母、數字、底線和連字號，以字母或數字開頭，最多 32 個字元。", "Key names use lowercase letters, digits, underscores and hyphens, start with a letter or digit, and have at most 32 characters.";
    notice_key_missing_title: "找不到金鑰「{name}」", "Key “{name}” not found";
    notice_key_missing_body: "MCP 連線沒有啟動。請執行 gputw-mcp-cli key add {name}，或在 GPUtw MCP 管理新增這支金鑰。", "The MCP connection did not start. Run gputw-mcp-cli key add {name}, or add the key in GPUtw MCP Manager.";
    notice_vault_title: "無法讀取金鑰「{name}」", "Cannot read key “{name}”";
    notice_vault_body: "這個環境無法使用 Windows 認證管理員，例如 AI 工具的沙箱。請在 MCP 用戶端設定 GPUTW_API_KEY。", "Windows Credential Manager is unavailable here, for example inside an AI tool's sandbox. Set GPUTW_API_KEY in the MCP client.";
    notice_key_rejected_title: "金鑰「{name}」無效", "Key “{name}” was rejected";
    notice_key_rejected_body: "GPUtw 拒絕了這支金鑰，可能已過期、被撤銷或平台暫時異常。連線仍會啟動，但帳號工具無法使用。請在 GPUtw MCP 管理更換金鑰。", "GPUtw rejected this key. It may have expired or been revoked, or the platform may be failing. The connection still starts, but account tools will not work. Replace the key in GPUtw MCP Manager.";
    notice_key_expired_title: "金鑰「{name}」已過到期日", "Key “{name}” is past its expiry date";
    notice_key_expired_body: "到期日為 {date}。請在 GPUtw MCP 管理更換金鑰。", "Its expiry date was {date}. Replace the key in GPUtw MCP Manager.";
    notice_key_expiring_title: "金鑰「{name}」即將到期", "Key “{name}” expires soon";
    notice_key_expiring_body: "到期日為 {date}（{days} 天後）。請及早在 GPUtw 建立新金鑰並更換。", "Its expiry date is {date} (in {days} days). Create a new key on GPUtw and replace it in time.";
    notice_key_today_title: "金鑰「{name}」今天到期", "Key “{name}” expires today";
    notice_key_today_body: "到期日為 {date}。請盡快更換金鑰。", "Its expiry date is {date}. Replace the key as soon as possible.";
```

把 `tray/src/session.rs` 整檔換成下列內容。`Group`、`Signals`、`forward_output`、`is_initialize_response` 與原檔相同；`Worker::start` 改為接收選好的金鑰；`run` 與 `Monitor` 加入金鑰選用、連線登記、背景檢查與通知：

```rust
use crate::clock::SystemClock;
use crate::connections;
use crate::data::DataDir;
use crate::instance;
use crate::keys::legacy::UserEnvironment;
use crate::keys::manager::{KeyManager, SessionCheck};
use crate::keys::name::KeyName;
use crate::keys::probe::GpuTwProber;
use crate::keys::resolve::{self, KeySource, Resolution, ResolveError};
use crate::keys::secret::Secret;
use crate::keys::status::KeyState;
use crate::keys::store::{KeyFile, Reminder};
use crate::keys::vault::{self, CredentialVault};
use crate::notice::{self, Notice, NoticeAction};
use crate::text::{fill, t};
use crate::tray::{self, Tray};
use crate::win::{event, shared, wide, Handle};
use serde_json::Value;
use std::io::{self, BufRead, BufReader, Write};
use std::mem::size_of_val;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::ptr::null;
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::JobObjects::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(25);
const CLIENT_CLOSE_GRACE: Duration = Duration::from_secs(2);
const UNSAFE_NODE_VARIABLES: [&str; 4] = [
    "NODE_OPTIONS",
    "NODE_PATH",
    "NODE_COMPILE_CACHE",
    "NODE_TLS_REJECT_UNAUTHORIZED",
];
/// How long a refused connection keeps its own icon up to show why.
const REFUSAL_NOTICE_TIME: Duration = Duration::from_secs(6);
/// How long a key notice waits for this group's tray icon to appear.
const NOTICE_DELIVERY_WINDOW: Duration = Duration::from_secs(30);

struct Group {
    quit: Handle,
    owner: Handle,
    window_class: String,
}

impl Group {
    fn open() -> io::Result<Self> {
        let suffix = instance::suffix()?;
        let quit = shared(event(Some(&wide(&format!(
            "Local\\GPUtwMcp.Closing{suffix}"
        ))))?)?;
        let owner = shared(Handle::new(unsafe {
            CreateMutexW(
                null(),
                0,
                wide(&format!("Local\\GPUtwMcp.Tray{suffix}")).as_ptr(),
            )
        })?)?;
        Ok(Self {
            quit,
            owner,
            window_class: format!("GPUtwMcpTrayWindow{suffix}"),
        })
    }
}

struct Signals {
    ready: Handle,
    client_closed: Handle,
    output_done: Handle,
}

impl Signals {
    fn new() -> io::Result<Self> {
        Ok(Self {
            ready: event(None)?,
            client_closed: event(None)?,
            output_done: event(None)?,
        })
    }
}

struct Worker {
    process: Child,
    _job: Handle,
}

impl Worker {
    fn start(signals: &Arc<Signals>, key: Option<&Secret>) -> io::Result<Self> {
        let bundle = std::env::current_exe()?.with_file_name("runtime");
        let node = bundle.join("node.exe");
        let entry = bundle.join("stdio.mjs");
        if !(node.is_file() && entry.is_file()) {
            return Err(io::Error::other(
                "Packaged runtime/node.exe or runtime/stdio.mjs is missing",
            ));
        }
        let job = Handle::new(unsafe { CreateJobObjectW(null(), null()) })?;
        let limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION {
            BasicLimitInformation: JOBOBJECT_BASIC_LIMIT_INFORMATION {
                LimitFlags: JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                ..Default::default()
            },
            ..Default::default()
        };
        if unsafe {
            SetInformationJobObject(
                job.raw(),
                JobObjectExtendedLimitInformation,
                (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                size_of_val(&limits) as u32,
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }

        let mut command = Command::new(node);
        command
            .arg(entry)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .creation_flags(CREATE_NO_WINDOW);
        apply_worker_env(&mut command, key);
        let mut worker = Self {
            process: command.spawn()?,
            _job: job,
        };
        drop(command);
        if unsafe { AssignProcessToJobObject(worker._job.raw(), worker.raw()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut input = worker.process.stdin.take().expect("piped stdin");
        let output = worker.process.stdout.take().expect("piped stdout");
        let input_signals = Arc::clone(signals);
        thread::Builder::new()
            .name("MCP input".into())
            .spawn(move || {
                let _ = io::copy(&mut io::stdin().lock(), &mut input);
                input_signals.client_closed.signal();
                drop(input);
            })?;
        let output_signals = Arc::clone(signals);
        thread::Builder::new()
            .name("MCP output".into())
            .spawn(move || {
                if forward_output(BufReader::new(output), io::stdout().lock(), &output_signals)
                    .is_err()
                {
                    output_signals.client_closed.signal();
                }
                output_signals.output_done.signal();
            })?;
        Ok(worker)
    }

    fn raw(&self) -> HANDLE {
        self.process.as_raw_handle() as HANDLE
    }

    fn stop(&mut self) {
        if !matches!(self.process.try_wait(), Ok(Some(_))) {
            let _ = self.process.kill();
            let _ = self.process.wait();
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The worker holds the API key. The Node variables would let the caller's environment load
/// other code into it or turn off TLS certificate checks, and the resolved key always
/// replaces whatever the worker would inherit (or removes it when there is none).
fn apply_worker_env(command: &mut Command, key: Option<&Secret>) {
    for name in UNSAFE_NODE_VARIABLES {
        command.env_remove(name);
    }
    match key {
        Some(secret) => {
            command.env(resolve::VARIABLE, secret.expose());
        }
        None => {
            command.env_remove(resolve::VARIABLE);
        }
    }
}

fn forward_output(
    mut source: impl BufRead,
    mut output: impl Write,
    signals: &Signals,
) -> io::Result<()> {
    let mut line = Vec::new();
    let mut ready = false;
    while source.read_until(b'\n', &mut line)? > 0 {
        output.write_all(&line)?;
        output.flush()?;
        if !ready && is_initialize_response(&line) {
            ready = true;
            signals.ready.signal();
        }
        line.clear();
    }
    Ok(())
}

fn is_initialize_response(line: &[u8]) -> bool {
    let Ok(message) = serde_json::from_slice::<Value>(line) else {
        return false;
    };
    let result = &message["result"];
    result["protocolVersion"].is_string()
        && result["serverInfo"].is_object()
        && result["capabilities"].is_object()
}

/// The grayed tray menu line for this connection's key.
pub fn key_line(source: KeySource, name: Option<&KeyName>, state: Option<KeyState>) -> String {
    let _ = (source, name, state);
    String::new()
}

/// The notice for a named key that GPUtw rejected, that is past its expiry date, or whose
/// expiry reminder is due.
pub fn key_notice(name: &KeyName, check: &SessionCheck) -> Option<Notice> {
    let _ = (name, check);
    None
}

pub fn refusal_notice(error: &ResolveError) -> Notice {
    let _ = error;
    Notice {
        title: String::new(),
        body: String::new(),
        action: NoticeAction::Manager,
        warning: true,
    }
}

fn resolve_key(flag: Option<&KeyName>) -> Result<Resolution, ResolveError> {
    let vault = CredentialVault::for_instance(instance::current().ok().flatten().as_deref());
    let default = DataDir::user()
        .ok()
        .and_then(|dir| KeyFile::load(&dir).default);
    resolve::resolve(
        flag,
        resolve::client_env(),
        default.as_ref(),
        &vault,
        &UserEnvironment,
    )
}

/// Checks the connection's named key in the background so the worker starts at once.
struct KeyWatch {
    done: Arc<Handle>,
    result: Receiver<Option<SessionCheck>>,
}

impl KeyWatch {
    fn start(name: KeyName) -> io::Result<Self> {
        let done = Arc::new(event(None)?);
        let signal = Arc::clone(&done);
        let (sender, result) = mpsc::channel();
        thread::Builder::new()
            .name("GPUtw key check".into())
            .spawn(move || {
                let _ = sender.send(check_session_key(&name));
                signal.signal();
            })?;
        Ok(Self { done, result })
    }
}

fn with_manager<T>(use_manager: impl FnOnce(&KeyManager<'_>) -> Option<T>) -> Option<T> {
    let vault = CredentialVault::current().ok()?;
    let dir = DataDir::user().ok()?;
    let manager = KeyManager {
        vault: &vault,
        prober: &GpuTwProber,
        clock: &SystemClock,
        dir: &dir,
    };
    use_manager(&manager)
}

fn check_session_key(name: &KeyName) -> Option<SessionCheck> {
    with_manager(|manager| manager.session_check(name).ok())
}

/// Records the reminder for this connection. `false` when another connection already did,
/// or when `keys.json` cannot be updated.
fn claim_reminder(name: &KeyName, stage: Reminder) -> bool {
    with_manager(|manager| manager.claim_reminder(name, stage).ok()).unwrap_or(false)
}

/// Undoes `claim_reminder` for a notice that was never shown, so the next connection retries.
fn release_reminder(name: &KeyName, stage: Reminder) {
    let _ = with_manager(|manager| manager.release_reminder(name, stage).ok());
}

/// A key notice waiting for this group's tray icon.
struct PendingNotice {
    notice: Notice,
    deadline: Instant,
    /// The reminder this notice claimed; released if the notice is never shown.
    reminder: Option<(KeyName, Reminder)>,
}

pub fn run(key: Option<KeyName>) -> io::Result<()> {
    let group = Group::open()?;
    if group.quit.is_set()? {
        return Err(io::Error::other(
            "GPUtw MCP is shutting down. Reconnect from the MCP client.",
        ));
    }
    let mut resolution = match resolve_key(key.as_ref()) {
        Ok(resolution) => resolution,
        Err(error) => {
            let notice = refusal_notice(&error);
            if !notice::deliver(&group.window_class, &notice) {
                notice::show_alone(&notice, REFUSAL_NOTICE_TIME);
            }
            return Err(io::Error::other(error.to_string()));
        }
    };
    let _registration = connections::register(resolution.name.as_ref(), resolution.source).ok();
    let signals = Arc::new(Signals::new()?);
    let mut worker = Worker::start(&signals, resolution.secret.as_ref())?;
    drop(resolution.secret.take());
    let watch = match (&resolution.name, resolution.source) {
        (Some(name), KeySource::Flag | KeySource::Default) => KeyWatch::start(name.clone()).ok(),
        _ => None,
    };
    let mut monitor = Monitor {
        group: &group,
        signals: &signals,
        tray: None,
        owns_tray: false,
        source: resolution.source,
        name: resolution.name.clone(),
        key_line: key_line(resolution.source, resolution.name.as_ref(), None),
        watch,
        notices: Vec::new(),
    };
    let result = monitor.wait(&mut worker);
    worker.stop();
    result
}

struct Monitor<'a> {
    group: &'a Group,
    signals: &'a Signals,
    tray: Option<Tray>,
    owns_tray: bool,
    source: KeySource,
    name: Option<KeyName>,
    key_line: String,
    watch: Option<KeyWatch>,
    notices: Vec<PendingNotice>,
}

impl Monitor<'_> {
    fn wait(&mut self, worker: &mut Worker) -> io::Result<()> {
        let handshake_deadline = Instant::now() + HANDSHAKE_TIMEOUT;
        let mut close_deadline = None;
        let mut tray_warning = false;
        loop {
            if self.group.quit.is_set()? {
                return Ok(());
            }
            let now = Instant::now();
            if close_deadline.is_none() && self.signals.client_closed.is_set()? {
                close_deadline = Some(now + CLIENT_CLOSE_GRACE);
            }
            if let Some(status) = worker.process.try_wait()? {
                unsafe { WaitForSingleObject(self.signals.output_done.raw(), 2000) };
                if close_deadline.is_some() || self.signals.client_closed.is_set()? {
                    return Ok(());
                }
                return Err(io::Error::other(format!(
                    "Official MCP exited unexpectedly ({status})"
                )));
            }
            let ready = self.signals.ready.is_set()?;
            let deadline = close_deadline.or_else(|| (!ready).then_some(handshake_deadline));
            if deadline.is_some_and(|time| now >= time) {
                return if close_deadline.is_some() {
                    Ok(())
                } else {
                    Err(io::Error::other(
                        "Official MCP did not complete initialization within 25 seconds",
                    ))
                };
            }
            let mut timeout = deadline.map_or(INFINITE, |time| {
                time.saturating_duration_since(now).as_millis().max(1) as u32
            });
            if let Some(tray) = &self.tray {
                if !tray.refresh(ready) {
                    if !tray_warning {
                        eprintln!("GPUtw MCP: Windows notification area is unavailable. Retrying.");
                        tray_warning = true;
                    }
                    timeout = timeout.min(1000);
                }
            }
            self.deliver_notices(now);
            if !self.notices.is_empty() {
                timeout = timeout.min(500);
            }

            let mut handles = vec![self.group.quit.raw(), worker.raw()];
            if close_deadline.is_none() {
                handles.push(self.signals.client_closed.raw());
            }
            if !ready {
                handles.push(self.signals.ready.raw());
            }
            let watch_index = self.watch.as_ref().map(|watch| {
                handles.push(watch.done.raw());
                handles.len() as u32 - 1
            });
            let owner_index = handles.len() as u32;
            if !self.owns_tray {
                handles.push(self.group.owner.raw());
            }
            let count = handles.len() as u32;
            let result = unsafe {
                MsgWaitForMultipleObjects(count, handles.as_ptr(), 0, timeout, QS_ALLINPUT)
            };
            if result == WAIT_FAILED {
                return Err(io::Error::last_os_error());
            }
            if result == WAIT_OBJECT_0 + count {
                tray::dispatch_messages();
            } else if watch_index.is_some_and(|index| result == WAIT_OBJECT_0 + index) {
                self.finish_watch();
            } else if !self.owns_tray
                && (result == WAIT_OBJECT_0 + owner_index
                    || result == WAIT_ABANDONED_0 + owner_index)
            {
                self.owns_tray = true;
                let info = tray::Lifetime {
                    quit: self.group.quit.raw(),
                    client_closed: self.signals.client_closed.raw(),
                    child: worker.raw(),
                };
                match Tray::new(&self.group.window_class, info) {
                    Ok(tray) => {
                        tray.set_key_line(self.key_line.clone());
                        self.tray = Some(tray);
                    }
                    Err(error) => eprintln!("GPUtw MCP: Could not create the tray window: {error}"),
                }
            }
        }
    }

    fn finish_watch(&mut self) {
        let Some(watch) = self.watch.take() else {
            return;
        };
        let Ok(Some(mut check)) = watch.result.try_recv() else {
            return;
        };
        self.key_line = key_line(self.source, self.name.as_ref(), Some(check.state));
        if let Some(tray) = &self.tray {
            tray.set_key_line(self.key_line.clone());
        }
        let Some(name) = self.name.clone() else {
            return;
        };
        // Connections that start together all see the same due reminder; only the one that
        // claims it shows it.
        if let Some(stage) = check.reminder {
            if !claim_reminder(&name, stage) {
                check.reminder = None;
            }
        }
        match key_notice(&name, &check) {
            Some(notice) => self.notices.push(PendingNotice {
                notice,
                deadline: Instant::now() + NOTICE_DELIVERY_WINDOW,
                reminder: check.reminder.map(|stage| (name, stage)),
            }),
            None => {
                if let Some(stage) = check.reminder {
                    release_reminder(&name, stage);
                }
            }
        }
    }

    /// Retries until this group's tray icon accepts the notice or the window passes. A
    /// reminder that was never shown is released so a later connection shows it.
    fn deliver_notices(&mut self, now: Instant) {
        let class = &self.group.window_class;
        let mut undelivered = Vec::new();
        self.notices.retain_mut(|pending| {
            if now >= pending.deadline {
                undelivered.extend(pending.reminder.take());
                return false;
            }
            !notice::deliver(class, &pending.notice)
        });
        for (name, stage) in undelivered {
            release_reminder(&name, stage);
        }
    }
}

impl Drop for Monitor<'_> {
    fn drop(&mut self) {
        // The connection ended before its tray icon took these notices.
        for pending in self.notices.drain(..) {
            if let Some((name, stage)) = pending.reminder {
                release_reminder(&name, stage);
            }
        }
        drop(self.tray.take());
        if self.owns_tray {
            unsafe { ReleaseMutex(self.group.owner.raw()) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::Date;
    use crate::keys::probe::Probe;

    fn name(text: &str) -> KeyName {
        KeyName::parse(text).unwrap()
    }

    fn check(state: KeyState, reminder: Option<Reminder>) -> SessionCheck {
        SessionCheck {
            state,
            reminder,
            probed: Some(Probe::Valid),
            expires: Date::parse("2026-12-11"),
        }
    }

    #[test]
    fn only_initialization_result_marks_the_connection_ready() {
        assert!(is_initialize_response(
            br#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-06-18","serverInfo":{"name":"gputw"},"capabilities":{"tools":{}}}}"#
        ));
        assert!(!is_initialize_response(
            br#"{"id":1,"error":{"message":"unsupported"}}"#
        ));
        assert!(!is_initialize_response(
            br#"{"id":2,"result":{"tools":[]}}"#
        ));
        assert!(!is_initialize_response(b"invalid"));
    }

    #[test]
    fn key_lines_name_the_key_and_flag_problems() {
        let text = t();
        let school = name("school");
        assert_eq!(
            key_line(KeySource::Flag, Some(&school), None),
            fill(text.tray_key_named, &[("name", "school")])
        );
        assert_eq!(
            key_line(KeySource::Default, Some(&school), Some(KeyState::Valid)),
            fill(text.tray_key_named, &[("name", "school")])
        );
        assert_eq!(
            key_line(KeySource::Flag, Some(&school), Some(KeyState::Rejected)),
            fill(
                text.tray_key_named_state,
                &[("name", "school"), ("state", &KeyState::Rejected.label(text))]
            )
        );
        assert_eq!(key_line(KeySource::ClientEnv, None, None), text.tray_key_client_env);
        assert_eq!(key_line(KeySource::Registry, None, None), text.tray_key_registry);
        assert_eq!(key_line(KeySource::Unset, None, None), text.tray_key_none);
    }

    #[test]
    fn notices_cover_rejection_expiry_and_reminders() {
        let text = t();
        let school = name("school");
        let rejected = key_notice(&school, &check(KeyState::Rejected, None)).unwrap();
        assert_eq!(rejected.title, fill(text.notice_key_rejected_title, &[("name", "school")]));
        assert_eq!(rejected.action, NoticeAction::Manager);
        let expired = key_notice(&school, &check(KeyState::Expired, None)).unwrap();
        assert_eq!(expired.title, fill(text.notice_key_expired_title, &[("name", "school")]));
        let soon = key_notice(&school, &check(KeyState::Expiring(3), Some(Reminder::Days3))).unwrap();
        assert_eq!(
            soon.body,
            fill(text.notice_key_expiring_body, &[("date", "2026-12-11"), ("days", "3")])
        );
        let today = key_notice(&school, &check(KeyState::Expiring(0), Some(Reminder::Today))).unwrap();
        assert_eq!(today.title, fill(text.notice_key_today_title, &[("name", "school")]));
        assert_eq!(key_notice(&school, &check(KeyState::Expiring(3), None)), None);
        assert_eq!(key_notice(&school, &check(KeyState::Valid, None)), None);
    }

    #[test]
    fn worker_environment_always_carries_the_resolved_key() {
        fn key_env(command: &Command) -> Option<Option<String>> {
            command
                .get_envs()
                .find(|(name, _)| *name == resolve::VARIABLE)
                .map(|(_, value)| value.map(|value| value.to_string_lossy().into_owned()))
        }
        let secret = Secret::from_input("gputw_live_flag1111").unwrap();
        let mut command = Command::new("node.exe");
        command.env(resolve::VARIABLE, "gputw_live_inherited9999");
        apply_worker_env(&mut command, Some(&secret));
        assert_eq!(key_env(&command), Some(Some("gputw_live_flag1111".to_owned())));
        let mut command = Command::new("node.exe");
        apply_worker_env(&mut command, None);
        assert_eq!(key_env(&command), Some(None));
        assert!(command
            .get_envs()
            .any(|(name, value)| name == "NODE_OPTIONS" && value.is_none()));
    }

    #[test]
    fn refusals_explain_the_fix() {
        let text = t();
        let missing = refusal_notice(&ResolveError::Missing(name("school")));
        assert_eq!(missing.body, fill(text.notice_key_missing_body, &[("name", "school")]));
        let unreadable = refusal_notice(&ResolveError::Unreadable(
            name("school"),
            io::Error::from_raw_os_error(1312),
        ));
        assert_eq!(unreadable.title, fill(text.notice_vault_title, &[("name", "school")]));
    }
}
```

`vault` 模組在 Step 3 的 `refusal_notice` 會用到。

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml session`
Expected: `key_lines_name_the_key_and_flag_problems`、`notices_cover_rejection_expiry_and_reminders`、`refusals_explain_the_fix` FAIL；`worker_environment_always_carries_the_resolved_key` 已 PASS（`apply_worker_env` 是從原本的 `Worker::start` 抽出，不是新行為）。`main.rs` 仍以 `session::run()` 呼叫而編譯失敗時，先做 Step 3 的 `main.rs` 修改再跑。

- [ ] **Step 3: 實作**

把 `key_line`、`key_notice`、`refusal_notice` 換成：

```rust
pub fn key_line(source: KeySource, name: Option<&KeyName>, state: Option<KeyState>) -> String {
    let text = t();
    match (source, name) {
        (KeySource::Flag | KeySource::Default, Some(name)) => {
            match state.filter(|state| state.needs_attention()) {
                Some(state) => fill(
                    text.tray_key_named_state,
                    &[("name", name.as_str()), ("state", &state.label(text))],
                ),
                None => fill(text.tray_key_named, &[("name", name.as_str())]),
            }
        }
        (KeySource::ClientEnv, _) => text.tray_key_client_env.to_owned(),
        (KeySource::Registry, _) => text.tray_key_registry.to_owned(),
        _ => text.tray_key_none.to_owned(),
    }
}

pub fn key_notice(name: &KeyName, check: &SessionCheck) -> Option<Notice> {
    let text = t();
    let (title, body) = match (check.state, check.reminder) {
        (KeyState::Rejected, _) => (text.notice_key_rejected_title, text.notice_key_rejected_body),
        (KeyState::Expired, _) => (text.notice_key_expired_title, text.notice_key_expired_body),
        (_, Some(Reminder::Today)) => (text.notice_key_today_title, text.notice_key_today_body),
        (KeyState::Expiring(_), Some(_)) => {
            (text.notice_key_expiring_title, text.notice_key_expiring_body)
        }
        _ => return None,
    };
    let date = check.expires.map(|date| date.to_string()).unwrap_or_default();
    let days = check.state.days_left().unwrap_or(0).to_string();
    let values = [("name", name.as_str()), ("date", date.as_str()), ("days", days.as_str())];
    Some(Notice {
        title: fill(title, &values),
        body: fill(body, &values),
        action: NoticeAction::Manager,
        warning: true,
    })
}

pub fn refusal_notice(error: &ResolveError) -> Notice {
    let text = t();
    let (name, title, body) = match error {
        ResolveError::Missing(name) => {
            (name, text.notice_key_missing_title, text.notice_key_missing_body)
        }
        ResolveError::Unreadable(name, error) if vault::is_unavailable(error) => {
            (name, text.notice_vault_title, text.notice_vault_body)
        }
        ResolveError::Unreadable(name, _) => {
            (name, text.notice_vault_title, text.notice_key_missing_body)
        }
    };
    let values = [("name", name.as_str())];
    Notice {
        title: fill(title, &values),
        body: fill(body, &values),
        action: NoticeAction::Manager,
        warning: true,
    }
}
```

在 `tray/src/main.rs`：

1. import 加入 `use gputw_mcp::keys::name::KeyName;`。
2. 把 `Some("--stdio") => match session::run() { … },` 整個分支換成 `Some("--stdio") => stdio(&arguments[1..]),`。
3. 在檔案最後加入：

```rust
fn stdio(rest: &[OsString]) -> ExitCode {
    let key = match rest {
        [] => None,
        [flag, name] if flag == "--key" => match name.to_str().and_then(KeyName::parse) {
            Some(name) => Some(name),
            None => {
                eprintln!("GPUtw MCP: {}", t().invalid_key_name);
                return ExitCode::from(2);
            }
        },
        _ => {
            eprintln!("{}", t().gui_usage);
            return ExitCode::from(2);
        }
    };
    match session::run(key) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("GPUtw MCP: {error}");
            ExitCode::FAILURE
        }
    }
}
```

- [ ] **Step 4: 跑測試與手動確認**

```powershell
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml
cargo +1.91.0 build --locked --manifest-path tray/Cargo.toml
$env:GPUTW_MCP_INSTANCE = 'manual-check'
'' | & tray/target/debug/gputw-mcp.exe --stdio --key nope; "exit $LASTEXITCODE"
Remove-Item Env:GPUTW_MCP_INSTANCE
```

Expected：所有測試 PASS；手動指令在 stderr 印出含 `gputw-mcp-cli key add nope` 的訊息、通知區短暫出現圖示與「找不到金鑰」通知、`exit 1`（`ExitCode::FAILURE`）。

- [ ] **Step 5: 檢查並 commit**

Run：三個 Global Constraints 檢查指令。

```powershell
git add tray/src/text.rs tray/src/main.rs tray/src/session.rs
git commit -m "Use named keys for --stdio connections and warn about rejected or expiring keys" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 16: GUI 基礎、模態對話框與金鑰輸入框

原生 Win32 控制項，不用對話框資源。`Form` trait 描述一個模態對話框；`run_modal` 建立視窗、停用擁有者、跑訊息迴圈（`IsDialogMessageW` 提供 Tab 與 Enter／Esc）。`Controls` 包裝建立與讀寫控制項，並依 DPI 縮放座標（座標一律以 96 DPI 為單位撰寫）。本任務也提供 CLI 在沒有主控台時使用的金鑰輸入框。

**Files:**
- Modify: `tray/Cargo.toml`（feature `Win32_System_Memory`、`Win32_UI_Controls`、`Win32_UI_HiDpi`、`Win32_UI_Input_KeyboardAndMouse`）, `tray/src/lib.rs`, `tray/src/text.rs`, `docs/adr/0002-native-win32-key-manager.md`
- Create: `tray/src/gui/mod.rs`, `tray/src/gui/form.rs`, `tray/src/gui/dialogs.rs`

**Interfaces:**
- Consumes: `Secret`、`zero_wide`、`KeyName`、`Date`、`wide`、`tray::dispatch_messages`、`text::{t, fill}`。
- Produces:
  - `gputw_mcp::gui::init()`、`gui::APP_ICON: u16 = 101`、`gui::Font`（`for_dpi(dpi: u32) -> Font`、`raw(&self) -> HFONT`）、`gui::scale(value: i32, dpi: u32) -> i32`、`gui::register_class(name: &[u16], procedure: WindowProcedure) -> bool`（`type WindowProcedure = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT`）、`gui::busy<T: Send>(owner: HWND, work: impl FnOnce() -> T + Send) -> T`、`gui::copy_text(owner: HWND, text: &str) -> bool`、`gui::clear_clipboard(owner: HWND)`、`gui::wrapped_lines(text: &str, units_per_line: usize) -> i32`。
  - `gputw_mcp::gui::form::Rect = (i32, i32, i32, i32)`（x, y, 寬, 高，96 DPI）。
  - `form::Controls`：`new(window: HWND) -> Controls`、`pub window: HWND`、`dpi(&self) -> u32`、`set_dpi(&mut self, dpi: u32)`、`px(&self, value: i32) -> i32`、`add(&self, class: PCWSTR, text: &str, style: u32, ex_style: u32, id: i32, rect: Rect) -> HWND`、`label`、`button(id, text, rect, default: bool)`、`checkbox(id, text, rect, checked: bool)`、`edit(id, text, rect, style: u32)`、`combo(id, rect, items: &[String], selected: usize)`、`set_items(id, items, selected)`、`date(id, rect)`、`item(id) -> HWND`、`text(id) -> String`、`set_text(id, &str)`、`secret(id) -> Option<Secret>`、`clear(id)`、`checked(id) -> bool`、`set_checked(id, bool)`、`selected(id) -> Option<usize>`、`date_value(id) -> Option<Date>`、`set_date(id, Option<Date>)`、`enable(id, bool)`、`show(id, bool)`、`focus(id)`、`place(id, rect)`、`refont(id)`。
  - `form::Form` trait：`title(&self) -> String`、`size(&self) -> (i32, i32)`、`create(&mut self, ui: &Controls)`、`command(&mut self, ui: &Controls, id: i32, code: u32) -> Option<bool>`（預設 `None`）、`accept(&mut self, ui: &Controls) -> bool`（預設 `true`）、`cancel(&mut self, ui: &Controls)`（預設不做事）、`timeout(&self) -> Option<u32>`（預設 `None`；有值時經過該毫秒數以取消關閉）。`form::run_modal(owner: HWND, form: &mut dyn Form) -> bool`。`form::window_text(window: HWND) -> String`。
  - `gputw_mcp::gui::dialogs::ask(owner: HWND, title: &str, message: &str, buttons: &[&str], default: usize) -> Option<usize>`、`prompt_text(owner, title: &str, label: &str, initial: &str) -> Option<String>`、`choose(owner, title: &str, label: &str, items: &[String], selected: usize) -> Option<usize>`、`prompt_secret(owner: HWND, name: &KeyName) -> Option<Secret>`（`SECRET_PROMPT_TIMEOUT_MS` = 5 分鐘後自動以取消關閉）、`summary_text(secret: Option<&Secret>) -> String`、`ok_cancel(ui: &Controls, top: i32, width: i32, ok_label: &str)`。
  - 新字串：`button_ok`、`button_cancel`、`button_save`、`secret_prompt_title`、`secret_prompt_label`、`key_entered`、`key_input_invalid`。

- [ ] **Step 1: 寫測試**

在 `tray/Cargo.toml` feature 清單加入 `"Win32_System_Memory"`、`"Win32_UI_Controls"`、`"Win32_UI_HiDpi"`、`"Win32_UI_Input_KeyboardAndMouse"`。在 `tray/src/lib.rs` 加入 `pub mod gui;`。在 `tray/src/text.rs` 的 `texts!` 最後加入：

```rust
    button_ok: "確定", "OK";
    button_cancel: "取消", "Cancel";
    button_save: "儲存", "Save";
    secret_prompt_title: "輸入金鑰", "Enter API key";
    secret_prompt_label: "貼上「{name}」的金鑰。金鑰不會顯示在畫面上。", "Paste the API key for “{name}”. It will not be shown.";
    key_entered: "已輸入：{summary}（{count} 字元）", "Entered: {summary} ({count} characters)";
    key_input_invalid: "金鑰只能包含英文字母、數字與符號，不能有空白。", "An API key contains only letters, digits and symbols, without spaces.";
```

建立 `tray/src/gui/mod.rs`：

```rust
//! Native Win32 windows for the manager and the CLI's key prompt.

pub mod dialogs;
pub mod form;

use crate::tray::dispatch_messages;
use std::mem::size_of;
use std::ptr::{copy_nonoverlapping, null, null_mut};
use std::thread;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::{
    CreateFontIndirectW, DeleteObject, COLOR_BTNFACE, HBRUSH, HFONT,
};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::UI::Controls::{
    InitCommonControlsEx, ICC_DATE_CLASSES, ICC_LINK_CLASS, ICC_LISTVIEW_CLASSES,
    ICC_STANDARD_CLASSES, ICC_TAB_CLASSES, INITCOMMONCONTROLSEX,
};
use windows_sys::Win32::UI::HiDpi::SystemParametersInfoForDpi;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// `CF_UNICODETEXT` from winuser.h; the constant lives in the unused Win32_System_Ole feature.
const CF_UNICODETEXT: u32 = 13;
pub const APP_ICON: u16 = 101;

pub type WindowProcedure = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

pub fn init() {
    let classes = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_STANDARD_CLASSES
            | ICC_LISTVIEW_CLASSES
            | ICC_TAB_CLASSES
            | ICC_DATE_CLASSES
            | ICC_LINK_CLASS,
    };
    unsafe { InitCommonControlsEx(&classes) };
}

/// The system message font at one DPI.
pub struct Font(HFONT);

impl Font {
    pub fn for_dpi(dpi: u32) -> Self {
        let mut metrics = NONCLIENTMETRICSW {
            cbSize: size_of::<NONCLIENTMETRICSW>() as u32,
            ..Default::default()
        };
        let font = unsafe {
            if SystemParametersInfoForDpi(
                SPI_GETNONCLIENTMETRICS,
                metrics.cbSize,
                (&raw mut metrics).cast(),
                0,
                dpi,
            ) != 0
            {
                CreateFontIndirectW(&metrics.lfMessageFont)
            } else {
                null_mut()
            }
        };
        Self(font)
    }

    pub fn raw(&self) -> HFONT {
        self.0
    }
}

impl Drop for Font {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { DeleteObject(self.0) };
        }
    }
}

/// Converts a length written for 96 DPI.
pub fn scale(value: i32, dpi: u32) -> i32 {
    value * dpi as i32 / 96
}

pub fn register_class(name: &[u16], procedure: WindowProcedure) -> bool {
    unsafe {
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            hIcon: LoadIconW(instance, usize::from(APP_ICON) as *const u16),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE + 1) as usize as HBRUSH,
            lpszClassName: name.as_ptr(),
            ..Default::default()
        };
        RegisterClassW(&class) != 0 || GetLastError() == ERROR_CLASS_ALREADY_EXISTS
    }
}

/// Runs slow work, such as a network probe, while the window keeps painting.
pub fn busy<T: Send>(owner: HWND, work: impl FnOnce() -> T + Send) -> T {
    thread::scope(|scope| {
        let task = scope.spawn(work);
        unsafe {
            EnableWindow(owner, 0);
            SetCursor(LoadCursorW(null_mut(), IDC_WAIT));
        }
        while !task.is_finished() {
            unsafe { MsgWaitForMultipleObjects(0, null(), 0, 50, QS_ALLINPUT) };
            dispatch_messages();
        }
        unsafe {
            EnableWindow(owner, 1);
            SetCursor(LoadCursorW(null_mut(), IDC_ARROW));
        }
        task.join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

pub fn copy_text(owner: HWND, text: &str) -> bool {
    let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        if OpenClipboard(owner) == 0 {
            return false;
        }
        let mut copied = EmptyClipboard() != 0;
        if copied {
            let memory = GlobalAlloc(GMEM_MOVEABLE, units.len() * 2);
            let target = if memory.is_null() {
                null_mut()
            } else {
                GlobalLock(memory)
            };
            if target.is_null() {
                if !memory.is_null() {
                    GlobalFree(memory);
                }
                copied = false;
            } else {
                copy_nonoverlapping(units.as_ptr(), target.cast::<u16>(), units.len());
                GlobalUnlock(memory);
                if SetClipboardData(CF_UNICODETEXT, memory).is_null() {
                    GlobalFree(memory);
                    copied = false;
                }
            }
        }
        CloseClipboard();
        copied
    }
}

pub fn clear_clipboard(owner: HWND) {
    unsafe {
        if OpenClipboard(owner) != 0 {
            EmptyClipboard();
            CloseClipboard();
        }
    }
}

/// Lines a static control needs, counting CJK characters as two units.
pub fn wrapped_lines(text: &str, units_per_line: usize) -> i32 {
    let _ = (text, units_per_line);
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_scale_with_dpi() {
        assert_eq!(scale(100, 96), 100);
        assert_eq!(scale(100, 144), 150);
        assert_eq!(scale(13, 120), 16);
    }

    #[test]
    fn wrapped_lines_count_explicit_breaks_and_wide_characters() {
        assert_eq!(wrapped_lines("", 10), 1);
        assert_eq!(wrapped_lines("abcdefghij", 10), 1);
        assert_eq!(wrapped_lines("abcdefghijk", 10), 2);
        assert_eq!(wrapped_lines("金鑰金鑰金", 10), 1);
        assert_eq!(wrapped_lines("金鑰金鑰金鑰", 10), 2);
        assert_eq!(wrapped_lines("a\nb\n", 10), 3);
    }
}
```

建立 `tray/src/gui/form.rs`：

```rust
//! Child controls positioned in 96-DPI units, and modal forms built from them.

use crate::clock::Date;
use crate::gui::{register_class, scale, Font};
use crate::keys::secret::{zero_wide, Secret};
use crate::win::wide;
use std::cell::{Cell, OnceCell, RefCell};
use std::ptr::{null, null_mut};
use windows_sys::core::PCWSTR;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{
    BST_CHECKED, BST_UNCHECKED, DATETIMEPICK_CLASSW, DTM_GETSYSTEMTIME, DTM_SETSYSTEMTIME,
    DTS_SHORTDATEFORMAT, DTS_SHOWNONE, GDT_NONE, GDT_VALID, WC_BUTTON, WC_COMBOBOXW, WC_EDIT,
    WC_STATIC,
};
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// x, y, width and height at 96 DPI.
pub type Rect = (i32, i32, i32, i32);

const FORM_CLASS: &str = "GPUtwMcpForm";

pub struct Controls {
    pub window: HWND,
    dpi: u32,
    font: Font,
}

impl Controls {
    pub fn new(window: HWND) -> Self {
        let dpi = unsafe { GetDpiForWindow(window) }.max(96);
        Self {
            window,
            dpi,
            font: Font::for_dpi(dpi),
        }
    }

    pub fn dpi(&self) -> u32 {
        self.dpi
    }

    pub fn set_dpi(&mut self, dpi: u32) {
        self.dpi = dpi;
        self.font = Font::for_dpi(dpi);
    }

    pub fn px(&self, value: i32) -> i32 {
        scale(value, self.dpi)
    }

    pub fn add(&self, class: PCWSTR, text: &str, style: u32, ex_style: u32, id: i32, rect: Rect) -> HWND {
        let text = wide(text);
        let control = unsafe {
            CreateWindowExW(
                ex_style,
                class,
                text.as_ptr(),
                WS_CHILD | WS_VISIBLE | style,
                self.px(rect.0),
                self.px(rect.1),
                self.px(rect.2),
                self.px(rect.3),
                self.window,
                id as isize as HMENU,
                GetModuleHandleW(null()),
                null(),
            )
        };
        unsafe { SendMessageW(control, WM_SETFONT, self.font.raw() as WPARAM, 1) };
        control
    }

    pub fn label(&self, id: i32, text: &str, rect: Rect) -> HWND {
        self.add(WC_STATIC, text, 0, 0, id, rect)
    }

    pub fn button(&self, id: i32, text: &str, rect: Rect, default: bool) -> HWND {
        let kind = if default { BS_DEFPUSHBUTTON } else { BS_PUSHBUTTON };
        self.add(WC_BUTTON, text, WS_TABSTOP | kind as u32, 0, id, rect)
    }

    pub fn checkbox(&self, id: i32, text: &str, rect: Rect, checked: bool) -> HWND {
        let control = self.add(WC_BUTTON, text, WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0, id, rect);
        self.set_checked(id, checked);
        control
    }

    pub fn edit(&self, id: i32, text: &str, rect: Rect, style: u32) -> HWND {
        self.add(
            WC_EDIT,
            text,
            WS_TABSTOP | ES_AUTOHSCROLL as u32 | style,
            WS_EX_CLIENTEDGE,
            id,
            rect,
        )
    }

    /// `rect.3` is ignored; the drop-down list gets room for several items.
    pub fn combo(&self, id: i32, rect: Rect, items: &[String], selected: usize) -> HWND {
        let control = self.add(
            WC_COMBOBOXW,
            "",
            WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32,
            0,
            id,
            (rect.0, rect.1, rect.2, 200),
        );
        self.set_items(id, items, selected);
        control
    }

    pub fn set_items(&self, id: i32, items: &[String], selected: usize) {
        let combo = self.item(id);
        unsafe {
            SendMessageW(combo, CB_RESETCONTENT, 0, 0);
            for item in items {
                let text = wide(item);
                SendMessageW(combo, CB_ADDSTRING, 0, text.as_ptr() as LPARAM);
            }
            SendMessageW(combo, CB_SETCURSEL, selected, 0);
        }
    }

    /// A date picker whose check box means "has an expiry date".
    pub fn date(&self, id: i32, rect: Rect) -> HWND {
        self.add(
            DATETIMEPICK_CLASSW,
            "",
            WS_TABSTOP | DTS_SHOWNONE | DTS_SHORTDATEFORMAT,
            0,
            id,
            rect,
        )
    }

    pub fn item(&self, id: i32) -> HWND {
        unsafe { GetDlgItem(self.window, id) }
    }

    pub fn text(&self, id: i32) -> String {
        window_text(self.item(id))
    }

    pub fn set_text(&self, id: i32, text: &str) {
        let text = wide(text);
        unsafe { SetWindowTextW(self.item(id), text.as_ptr()) };
    }

    /// Reads a key from an edit control and zeroes the copy it read.
    pub fn secret(&self, id: i32) -> Option<Secret> {
        let control = self.item(id);
        let length = unsafe { GetWindowTextLengthW(control) }.max(0) as usize;
        let mut buffer = vec![0u16; length + 1];
        let copied =
            unsafe { GetWindowTextW(control, buffer.as_mut_ptr(), buffer.len() as i32) }.max(0)
                as usize;
        let raw = Secret::new(String::from_utf16_lossy(&buffer[..copied]));
        zero_wide(&mut buffer);
        Secret::from_input(raw?.expose())
    }

    pub fn clear(&self, id: i32) {
        self.set_text(id, "");
    }

    pub fn checked(&self, id: i32) -> bool {
        unsafe { SendMessageW(self.item(id), BM_GETCHECK, 0, 0) == BST_CHECKED as isize }
    }

    pub fn set_checked(&self, id: i32, checked: bool) {
        let state = if checked { BST_CHECKED } else { BST_UNCHECKED };
        unsafe { SendMessageW(self.item(id), BM_SETCHECK, state as WPARAM, 0) };
    }

    pub fn selected(&self, id: i32) -> Option<usize> {
        usize::try_from(unsafe { SendMessageW(self.item(id), CB_GETCURSEL, 0, 0) }).ok()
    }

    pub fn date_value(&self, id: i32) -> Option<Date> {
        let mut time = SYSTEMTIME::default();
        let result = unsafe {
            SendMessageW(
                self.item(id),
                DTM_GETSYSTEMTIME,
                0,
                (&raw mut time) as LPARAM,
            )
        };
        if result != GDT_VALID as isize {
            return None;
        }
        Date::new(
            i32::from(time.wYear),
            u32::from(time.wMonth),
            u32::from(time.wDay),
        )
    }

    pub fn set_date(&self, id: i32, date: Option<Date>) {
        let control = self.item(id);
        match date {
            Some(date) => {
                let time = SYSTEMTIME {
                    wYear: date.year() as u16,
                    wMonth: date.month() as u16,
                    wDay: date.day() as u16,
                    ..Default::default()
                };
                unsafe {
                    SendMessageW(
                        control,
                        DTM_SETSYSTEMTIME,
                        GDT_VALID as WPARAM,
                        (&raw const time) as LPARAM,
                    )
                };
            }
            None => unsafe {
                SendMessageW(control, DTM_SETSYSTEMTIME, GDT_NONE as WPARAM, 0);
            },
        }
    }

    pub fn enable(&self, id: i32, enabled: bool) {
        unsafe { EnableWindow(self.item(id), i32::from(enabled)) };
    }

    pub fn show(&self, id: i32, visible: bool) {
        unsafe { ShowWindow(self.item(id), if visible { SW_SHOW } else { SW_HIDE }) };
    }

    pub fn focus(&self, id: i32) {
        unsafe { SetFocus(self.item(id)) };
    }

    pub fn place(&self, id: i32, rect: Rect) {
        unsafe {
            MoveWindow(
                self.item(id),
                self.px(rect.0),
                self.px(rect.1),
                self.px(rect.2),
                self.px(rect.3),
                1,
            )
        };
    }

    pub fn refont(&self, id: i32) {
        unsafe { SendMessageW(self.item(id), WM_SETFONT, self.font.raw() as WPARAM, 1) };
    }
}

pub fn window_text(window: HWND) -> String {
    let length = unsafe { GetWindowTextLengthW(window) }.max(0) as usize;
    let mut buffer = vec![0u16; length + 1];
    let copied =
        unsafe { GetWindowTextW(window, buffer.as_mut_ptr(), buffer.len() as i32) }.max(0) as usize;
    String::from_utf16_lossy(&buffer[..copied])
}

/// A modal window. `create` builds controls; IDOK calls `accept`, IDCANCEL calls `cancel`.
pub trait Form {
    fn title(&self) -> String;
    /// Client size at 96 DPI.
    fn size(&self) -> (i32, i32);
    fn create(&mut self, ui: &Controls);
    /// Any other WM_COMMAND. `Some(true)` closes as accepted, `Some(false)` as cancelled.
    fn command(&mut self, _ui: &Controls, _id: i32, _code: u32) -> Option<bool> {
        None
    }
    /// Return `false` to keep the form open.
    fn accept(&mut self, _ui: &Controls) -> bool {
        true
    }
    fn cancel(&mut self, _ui: &Controls) {}
    /// Milliseconds after which the form closes as cancelled. `None` waits forever.
    fn timeout(&self) -> Option<u32> {
        None
    }
}

/// Timer that closes a form whose `timeout` elapsed.
const TIMEOUT_TIMER: usize = 1;

struct Host<'a> {
    form: RefCell<&'a mut dyn Form>,
    controls: OnceCell<Controls>,
    result: Cell<Option<bool>>,
}

impl Host<'_> {
    fn command(&self, id: i32, code: u32) {
        let Some(controls) = self.controls.get() else {
            return;
        };
        // Nested messages while a handler shows a dialog or waits on the network are dropped.
        let Ok(mut form) = self.form.try_borrow_mut() else {
            return;
        };
        let outcome = match id {
            IDOK => form.accept(controls).then_some(true),
            IDCANCEL => {
                form.cancel(controls);
                Some(false)
            }
            _ => form.command(controls, id, code),
        };
        if outcome.is_some() {
            self.result.set(outcome);
        }
    }
}

/// Shows `form` modally over `owner` (which may be null) and returns whether it was accepted.
pub fn run_modal(owner: HWND, form: &mut dyn Form) -> bool {
    let class = wide(FORM_CLASS);
    if !register_class(&class, form_proc) {
        return false;
    }
    let title = wide(&form.title());
    let (width, height) = form.size();
    let host = Host {
        form: RefCell::new(form),
        controls: OnceCell::new(),
        result: Cell::new(None),
    };
    let style = WS_POPUP | WS_CAPTION | WS_SYSMENU;
    let ex_style = WS_EX_DLGMODALFRAME | WS_EX_CONTROLPARENT;
    let window = unsafe {
        CreateWindowExW(
            ex_style,
            class.as_ptr(),
            title.as_ptr(),
            style,
            0,
            0,
            0,
            0,
            owner,
            null_mut(),
            GetModuleHandleW(null()),
            (&raw const host).cast(),
        )
    };
    if window.is_null() {
        return false;
    }
    let controls = Controls::new(window);
    place(window, owner, (controls.px(width), controls.px(height)), style, ex_style, controls.dpi());
    let _ = host.controls.set(controls);
    if let (Some(controls), Ok(mut form)) = (host.controls.get(), host.form.try_borrow_mut()) {
        form.create(controls);
        if let Some(timeout) = form.timeout() {
            unsafe { SetTimer(window, TIMEOUT_TIMER, timeout, None) };
        }
    }
    unsafe {
        if !owner.is_null() {
            EnableWindow(owner, 0);
        }
        ShowWindow(window, SW_SHOW);
        SetForegroundWindow(window);
    }
    let mut message = MSG::default();
    while host.result.get().is_none() {
        let status = unsafe { GetMessageW(&mut message, null_mut(), 0, 0) };
        if status == -1 {
            break;
        }
        if status == 0 {
            unsafe { PostQuitMessage(message.wParam as i32) };
            break;
        }
        unsafe {
            if IsDialogMessageW(window, &message) == 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
    unsafe {
        if !owner.is_null() {
            EnableWindow(owner, 1);
            SetForegroundWindow(owner);
        }
        DestroyWindow(window);
    }
    host.result.get().unwrap_or(false)
}

/// Centers a window of the given client size over its owner, or over the work area.
fn place(window: HWND, owner: HWND, client: (i32, i32), style: u32, ex_style: u32, dpi: u32) {
    let mut frame = RECT {
        left: 0,
        top: 0,
        right: client.0,
        bottom: client.1,
    };
    unsafe { AdjustWindowRectExForDpi(&mut frame, style, 0, ex_style, dpi) };
    let (width, height) = (frame.right - frame.left, frame.bottom - frame.top);
    let mut area = RECT::default();
    let found = !owner.is_null() && unsafe { GetWindowRect(owner, &mut area) } != 0;
    if !found {
        unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut area).cast(), 0) };
    }
    let x = area.left + (area.right - area.left - width) / 2;
    let y = area.top + (area.bottom - area.top - height) / 2;
    unsafe { SetWindowPos(window, null_mut(), x, y, width, height, SWP_NOZORDER | SWP_NOACTIVATE) };
}

unsafe extern "system" fn form_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        let create = unsafe { &*(lparam as *const CREATESTRUCTW) };
        unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, create.lpCreateParams as isize) };
    }
    let pointer = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as *const Host<'static>;
    let Some(host) = (unsafe { pointer.as_ref() }) else {
        return unsafe { DefWindowProcW(window, message, wparam, lparam) };
    };
    match message {
        WM_COMMAND => {
            host.command((wparam & 0xffff) as i32, ((wparam >> 16) & 0xffff) as u32);
            0
        }
        WM_CLOSE => {
            host.command(IDCANCEL, BN_CLICKED);
            0
        }
        WM_TIMER if wparam == TIMEOUT_TIMER => {
            unsafe { KillTimer(window, TIMEOUT_TIMER) };
            host.command(IDCANCEL, BN_CLICKED);
            0
        }
        WM_NCDESTROY => {
            unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, 0) };
            unsafe { DefWindowProcW(window, message, wparam, lparam) }
        }
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}
```

建立 `tray/src/gui/dialogs.rs`：

```rust
//! Small modal dialogs: a question with custom buttons, text input, a choice, a key prompt.

use crate::gui::form::{run_modal, Controls, Form};
use crate::gui::{init, wrapped_lines};
use crate::keys::name::KeyName;
use crate::keys::secret::Secret;
use crate::text::{fill, t};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Controls::EM_SETSEL;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SendMessageW, EN_CHANGE, ES_PASSWORD, IDCANCEL, IDOK,
};

const MESSAGE: i32 = 10;
const EDIT: i32 = 11;
const SUMMARY: i32 = 12;
const COMBO: i32 = 13;
const FIRST_BUTTON: i32 = 100;
const WIDTH: i32 = 420;
const BUTTON_WIDTH: i32 = 100;
const LINE_HEIGHT: i32 = 18;
/// Average Latin characters per line of a 388-pixel label at 96 DPI.
const UNITS_PER_LINE: usize = 54;

/// OK and Cancel at the bottom right. OK is the default button.
pub fn ok_cancel(ui: &Controls, top: i32, width: i32, ok_label: &str) {
    ui.button(IDOK, ok_label, (width - 16 - 2 * BUTTON_WIDTH - 8, top, BUTTON_WIDTH, 28), true);
    ui.button(IDCANCEL, t().button_cancel, (width - 16 - BUTTON_WIDTH, top, BUTTON_WIDTH, 28), false);
}

/// "已輸入：gputw_live_…a1b2（43 字元）", or nothing when the field is empty or invalid.
pub fn summary_text(secret: Option<&Secret>) -> String {
    let _ = secret;
    String::new()
}

struct Ask<'a> {
    title: &'a str,
    message: &'a str,
    buttons: &'a [&'a str],
    default: usize,
    chosen: Option<usize>,
}

impl Ask<'_> {
    fn lines(&self) -> i32 {
        wrapped_lines(self.message, UNITS_PER_LINE).max(1)
    }
}

impl Form for Ask<'_> {
    fn title(&self) -> String {
        self.title.to_owned()
    }

    fn size(&self) -> (i32, i32) {
        (WIDTH, 16 + self.lines() * LINE_HEIGHT + 16 + 28 + 16)
    }

    fn create(&mut self, ui: &Controls) {
        let height = self.lines() * LINE_HEIGHT;
        ui.label(MESSAGE, self.message, (16, 16, WIDTH - 32, height));
        let top = 16 + height + 16;
        let count = self.buttons.len() as i32;
        for (index, label) in self.buttons.iter().enumerate() {
            let x = WIDTH - 16 - (count - index as i32) * (BUTTON_WIDTH + 8) + 8;
            ui.button(
                FIRST_BUTTON + index as i32,
                label,
                (x, top, BUTTON_WIDTH, 28),
                index == self.default,
            );
        }
        ui.focus(FIRST_BUTTON + self.default as i32);
    }

    fn command(&mut self, _ui: &Controls, id: i32, _code: u32) -> Option<bool> {
        let index = usize::try_from(id - FIRST_BUTTON)
            .ok()
            .filter(|index| *index < self.buttons.len())?;
        self.chosen = Some(index);
        Some(true)
    }

    fn accept(&mut self, _ui: &Controls) -> bool {
        self.chosen = Some(self.default);
        true
    }

    fn cancel(&mut self, _ui: &Controls) {
        self.chosen = None;
    }
}

/// Asks a question with custom buttons. Enter picks `default`; Esc returns `None`.
pub fn ask(owner: HWND, title: &str, message: &str, buttons: &[&str], default: usize) -> Option<usize> {
    let mut form = Ask {
        title,
        message,
        buttons,
        default,
        chosen: None,
    };
    run_modal(owner, &mut form);
    form.chosen
}

struct TextPrompt<'a> {
    title: &'a str,
    label: &'a str,
    initial: &'a str,
    result: Option<String>,
}

impl Form for TextPrompt<'_> {
    fn title(&self) -> String {
        self.title.to_owned()
    }

    fn size(&self) -> (i32, i32) {
        (WIDTH, 140)
    }

    fn create(&mut self, ui: &Controls) {
        ui.label(MESSAGE, self.label, (16, 16, WIDTH - 32, 36));
        let edit = ui.edit(EDIT, self.initial, (16, 56, WIDTH - 32, 24), 0);
        ok_cancel(ui, 96, WIDTH, t().button_ok);
        ui.focus(EDIT);
        unsafe { SendMessageW(edit, EM_SETSEL, 0, -1) };
    }

    fn accept(&mut self, ui: &Controls) -> bool {
        self.result = Some(ui.text(EDIT).trim().to_owned());
        true
    }
}

pub fn prompt_text(owner: HWND, title: &str, label: &str, initial: &str) -> Option<String> {
    let mut form = TextPrompt {
        title,
        label,
        initial,
        result: None,
    };
    run_modal(owner, &mut form).then_some(form.result).flatten()
}

struct Choose<'a> {
    title: &'a str,
    label: &'a str,
    items: &'a [String],
    selected: usize,
    result: Option<usize>,
}

impl Form for Choose<'_> {
    fn title(&self) -> String {
        self.title.to_owned()
    }

    fn size(&self) -> (i32, i32) {
        (WIDTH, 140)
    }

    fn create(&mut self, ui: &Controls) {
        ui.label(MESSAGE, self.label, (16, 16, WIDTH - 32, 36));
        ui.combo(COMBO, (16, 56, WIDTH - 32, 24), self.items, self.selected);
        ok_cancel(ui, 96, WIDTH, t().button_ok);
        ui.focus(COMBO);
    }

    fn accept(&mut self, ui: &Controls) -> bool {
        self.result = ui.selected(COMBO);
        true
    }
}

pub fn choose(owner: HWND, title: &str, label: &str, items: &[String], selected: usize) -> Option<usize> {
    let mut form = Choose {
        title,
        label,
        items,
        selected,
        result: None,
    };
    run_modal(owner, &mut form).then_some(form.result).flatten()
}

struct SecretPrompt<'a> {
    name: &'a KeyName,
    secret: Option<Secret>,
}

impl Form for SecretPrompt<'_> {
    fn title(&self) -> String {
        t().secret_prompt_title.to_owned()
    }

    fn size(&self) -> (i32, i32) {
        (WIDTH, 170)
    }

    fn create(&mut self, ui: &Controls) {
        let text = t();
        ui.label(
            MESSAGE,
            &fill(text.secret_prompt_label, &[("name", self.name.as_str())]),
            (16, 16, WIDTH - 32, 36),
        );
        ui.edit(EDIT, "", (16, 56, WIDTH - 32, 24), ES_PASSWORD as u32);
        ui.label(SUMMARY, "", (16, 86, WIDTH - 32, 18));
        ok_cancel(ui, 124, WIDTH, text.button_ok);
        ui.focus(EDIT);
    }

    fn command(&mut self, ui: &Controls, id: i32, code: u32) -> Option<bool> {
        if id == EDIT && code == EN_CHANGE {
            ui.set_text(SUMMARY, &summary_text(ui.secret(EDIT).as_ref()));
        }
        None
    }

    fn accept(&mut self, ui: &Controls) -> bool {
        match ui.secret(EDIT) {
            Some(secret) => {
                self.secret = Some(secret);
                ui.clear(EDIT);
                true
            }
            None => {
                ui.set_text(SUMMARY, t().key_input_invalid);
                ui.focus(EDIT);
                false
            }
        }
    }

    fn cancel(&mut self, ui: &Controls) {
        ui.clear(EDIT);
    }

    /// The CLI waits on this window. If it never reaches the user's desktop (for example a
    /// sandbox under another account), give up instead of hanging the command forever.
    fn timeout(&self) -> Option<u32> {
        Some(SECRET_PROMPT_TIMEOUT_MS)
    }
}

/// How long the masked key prompt waits before it closes as cancelled.
pub const SECRET_PROMPT_TIMEOUT_MS: u32 = 5 * 60 * 1000;

/// A masked key prompt for `gputw-mcp-cli` when standard input is not a console, so an
/// AI assistant can run the command without ever seeing the key. Closes as cancelled
/// (`None`) after `SECRET_PROMPT_TIMEOUT_MS`.
pub fn prompt_secret(owner: HWND, name: &KeyName) -> Option<Secret> {
    init();
    let mut form = SecretPrompt { name, secret: None };
    run_modal(owner, &mut form);
    form.secret
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summaries_show_only_the_tail_and_length() {
        let secret = Secret::from_input("gputw_live_abcdefgh1234").unwrap();
        assert_eq!(
            summary_text(Some(&secret)),
            fill(t().key_entered, &[("summary", "gputw_live_…1234"), ("count", "23")])
        );
        assert_eq!(summary_text(None), "");
    }
}
```

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml gui`
Expected: `wrapped_lines_count_explicit_breaks_and_wide_characters` 與 `summaries_show_only_the_tail_and_length` FAIL。

- [ ] **Step 3: 實作**

在 `tray/src/gui/mod.rs` 把 `wrapped_lines` 換成：

```rust
pub fn wrapped_lines(text: &str, units_per_line: usize) -> i32 {
    let per_line = units_per_line.max(1);
    text.split('\n')
        .map(|line| {
            let units: usize = line.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum();
            units.div_ceil(per_line).max(1) as i32
        })
        .sum()
}
```

在 `tray/src/gui/dialogs.rs` 把 `summary_text` 換成：

```rust
pub fn summary_text(secret: Option<&Secret>) -> String {
    secret.map_or_else(String::new, |secret| {
        fill(
            t().key_entered,
            &[
                ("summary", &secret.summary()),
                ("count", &secret.char_count().to_string()),
            ],
        )
    })
}
```

- [ ] **Step 4: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml gui`
Expected: 3 個測試 PASS。視窗行為在 Task 17 Step 6 與 Task 20 Step 5 手動確認。

- [ ] **Step 5: 更新 ADR 0002**

ADR 0002 寫的是「through dialog resources」，但本計畫以程式建立控制項，好讓所有介面字串都留在 `text.rs`（規格 2.2）。在 `docs/adr/0002-native-win32-key-manager.md` 第一段，把

```markdown
It uses only `windows-sys`, through dialog resources, a ListView and `ES_PASSWORD` edit controls.
```

換成

```markdown
It uses only `windows-sys`, with native controls (a ListView and `ES_PASSWORD` edit controls among them) created in code rather than from `.rc` dialog resources, so every interface string stays in one module (`text.rs`) and follows the Windows display language.
```

- [ ] **Step 6: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先 fmt）。

```powershell
git add tray/Cargo.toml tray/src/lib.rs tray/src/text.rs tray/src/gui/mod.rs tray/src/gui/form.rs tray/src/gui/dialogs.rs docs/adr/0002-native-win32-key-manager.md
git commit -m "Add native modal forms and a masked key prompt" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 17: CLI 架構、主控台輸入、`key list`／`add`／`rotate`、`connections`

**Files:**
- Modify: `tray/Cargo.toml`（feature `Win32_System_Console`）, `tray/src/lib.rs`, `tray/src/text.rs`
- Create: `tray/src/console.rs`, `tray/src/mcp_config.rs`, `tray/src/cli/keys.rs`, `tray/src/cli/testing.rs`
- Modify: `tray/src/cli/mod.rs`（整檔替換）

**Interfaces:**
- Consumes: `args::contains_secret`、`KeyManager`、`KeyError`、`NewKey`、`DAILY_PROBE_AGE`、`KeyState`、`Probe`、`Vault`、`CredentialVault`、`Prober`、`GpuTwProber`、`Clock`、`SystemClock`、`DataDir`、`LegacyEnv`、`UserEnvironment`、`resolve::client_env`、`connections::{list, count_for, Connection}`、`clock::{format_local, filetime_to_unix, Date}`、`dialogs::prompt_secret`、測試用的 `MemoryVault`、`FixedProber`、`FixedClock`、`TestDir`、`FakeLegacy`。
- Produces:
  - `gputw_mcp::console::stdin_is_console() -> bool`、`console::read_hidden() -> io::Result<Option<Secret>>`（Ctrl+C 時還原主控台模式並回傳 `ErrorKind::Interrupted`，`ConsolePrompt` 轉成取消，結束碼 6）。
  - `gputw_mcp::mcp_config::SERVER_NAME = "gputw"`、`launcher_args(key: Option<&KeyName>) -> Vec<String>`、`codex_command(launcher: &Path, key: Option<&KeyName>) -> String`（PowerShell，路徑以單引號包住）、`json_config(launcher: &Path, key: Option<&KeyName>) -> Value`、`is_temporary(path: &Path, temp_dirs: &[PathBuf]) -> bool`、`normalize(path: &Path) -> PathBuf`、`temp_dirs() -> Vec<PathBuf>`、`in_temporary_folder(path: &Path) -> bool`。
  - `gputw_mcp::cli::SCHEMA_VERSION: u64 = 1`、`cli::Exit { Success = 0, Error = 1, Usage = 2, NotFound = 3, Rejected = 4, Unreachable = 5, Cancelled = 6 }`（`#[repr(u8)]`）。
  - `cli::Failure { pub exit: Exit, pub code: &'static str, pub message: String }`：`usage(message)`、`error(code, message)`、`not_found(name: &KeyName)`、`cancelled()`、`io(error: io::Error)`、`key(error: KeyError)`、`rejected()`。
  - `cli::Report { pub exit: Exit, pub json: Value, pub text: String, pub warnings: Vec<String> }`：`new(json: Value, text: impl Into<String>) -> Report`、`warn(self, warning: impl Into<String>) -> Report`、`with_exit(self, exit: Exit) -> Report`。
  - `cli::Prompt` trait：`secret(&mut self, name: &KeyName, from_stdin: bool) -> io::Result<Option<Secret>>`（`Ok(None)` 表示取消，`ErrorKind::InvalidData` 表示輸入不是金鑰）、`confirm(&mut self, question: &str) -> Option<bool>`（`None` 表示沒有互動主控台）。`cli::ConsolePrompt` 實作它。
  - `cli::Context<'a> { pub vault: &'a dyn Vault, pub prober: &'a dyn Prober, pub clock: &'a dyn Clock, pub dir: &'a DataDir, pub legacy: &'a dyn LegacyEnv, pub prompt: &'a mut dyn Prompt, pub connections: &'a dyn Fn() -> Vec<Connection>, pub client_env: &'a dyn Fn() -> Option<Secret>, pub launcher: PathBuf, pub in_temp: bool }`、`Context::manager(&self) -> KeyManager<'_>`。
  - `cli::Parsed`（`positional: Vec<String>`、`value(&self, flag: &str) -> Option<&str>`、`switch(&self, flag: &str) -> bool`）、`cli::parse(args: &[String], value_flags: &[&str], switches: &[&str]) -> Result<Parsed, Failure>`。
  - `cli::run(args: Vec<OsString>, cx: &mut Context, out: &mut dyn Write, err: &mut dyn Write) -> Exit`、`cli::main(args: Vec<OsString>) -> u8`、`cli::with_schema(value: Value) -> Value`。
  - `cli::keys::run(args: &[String], cx: &mut Context) -> Result<Report, Failure>`、`cli::keys::connections(args: &[String], cx: &mut Context) -> Result<Report, Failure>`，以及給 Task 18 用的 `pub(super)` 輔助函式 `key_name`、`one_name`、`no_positional`、`parse_expiry`、`extra_argument`。
  - 測試專用：`cli::testing::{Harness, Outcome, ScriptedPrompt}`。
  - 新字串：`cli_no_keys`、`cli_list_header`、`cli_default_mark`、`never_expires`、`cli_key_added`、`cli_key_rotated`、`cli_key_rejected_not_saved`、`cli_saved_unchecked`、`cli_hint_default`、`cli_bad_date`、`cli_cancelled`、`cli_enter_secret`、`cli_extra_arguments`、`cli_missing_value`、`cli_unknown_flag`、`cli_missing_name`、`cli_no_connections`、`cli_connections_header`、`unknown_client_name`。

JSON 輸出格式（所有物件都另有 `"schemaVersion": 1`）：
- `key list`：`{"keys": [{"name", "default": bool, "tail", "expires": "yyyy-mm-dd"|null, "status", "daysLeft": n|null, "checkedAt": n|null, "connections": n}]}`。
- `key add`／`key rotate`：`{"name", "default": bool, "status", "tail"}`。
- `connections`：`{"connections": [{"pid", "client", "key": name|null, "source", "startedAt": unix 秒}]}`。
- 錯誤：`{"error": {"code", "message"}}`，同時把訊息寫到 stderr。

- [ ] **Step 1: 寫輔助模組與測試**

在 `tray/Cargo.toml` feature 清單加入 `"Win32_System_Console"`；在 `tray/src/lib.rs` 加入 `pub mod console;` 與 `pub mod mcp_config;`。在 `tray/src/text.rs` 的 `texts!` 最後加入：

```rust
    cli_no_keys: "還沒有具名金鑰。執行 gputw-mcp-cli key add <名稱> 新增一支。", "No named keys yet. Run gputw-mcp-cli key add <name> to add one.";
    cli_list_header: "名稱 | 預設 | 到期日 | 狀態 | 金鑰結尾 | 使用中", "Name | Default | Expiry date | Status | Key ending | In use";
    cli_default_mark: "預設", "default";
    never_expires: "不會到期", "Never";
    cli_key_added: "已新增金鑰「{name}」（結尾 {tail}）。", "Added key “{name}” (ending {tail}).";
    cli_key_rotated: "已更換金鑰「{name}」（結尾 {tail}）。到期日與檢測紀錄已重設。", "Replaced key “{name}” (ending {tail}). Its expiry date and check history were reset.";
    cli_key_rejected_not_saved: "GPUtw 拒絕了這支金鑰，所以沒有儲存。請確認貼上的是正確的金鑰；若仍要儲存，請加上 --no-check。", "GPUtw rejected this key, so it was not saved. Check that you pasted the right key, or add --no-check to save it anyway.";
    cli_saved_unchecked: "無法連線 GPUtw，金鑰已儲存，狀態為「未檢查」。之後可執行 gputw-mcp-cli key check {name}。", "Could not reach GPUtw. The key was saved but not checked. Run gputw-mcp-cli key check {name} later.";
    cli_hint_default: "還沒有預設金鑰，沒有指定 --key 的連線不會使用「{name}」。要設為預設請執行 gputw-mcp-cli key default {name}。", "No default key is set, so connections without --key will not use “{name}”. Run gputw-mcp-cli key default {name} to make it the default.";
    cli_bad_date: "到期日格式應為 yyyy-mm-dd 或 never。", "Use yyyy-mm-dd or never for the expiry date.";
    cli_cancelled: "已取消。", "Cancelled.";
    cli_enter_secret: "貼上「{name}」的金鑰（不會顯示），按 Enter 完成：", "Paste the API key for “{name}” (hidden), then press Enter: ";
    cli_extra_arguments: "多了無法辨識的參數：{argument}", "Unexpected argument: {argument}";
    cli_missing_value: "{flag} 需要一個值。", "{flag} needs a value.";
    cli_unknown_flag: "不認得的選項：{flag}", "Unknown option: {flag}";
    cli_missing_name: "請指定金鑰名稱。", "Specify a key name.";
    cli_no_connections: "目前沒有連線。", "No active connections.";
    cli_connections_header: "PID | 用戶端 | 金鑰 | 來源 | 開始時間", "PID | Client | Key | Source | Started";
    unknown_client_name: "未知", "Unknown";
```

建立 `tray/src/console.rs`：

```rust
//! Hidden key entry on an interactive console.

use crate::keys::secret::{zero_wide, Secret};
use std::io;
use std::ptr::null;
use std::sync::atomic::{AtomicBool, Ordering};
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{ERROR_OPERATION_ABORTED, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Console::{
    GetConsoleMode, GetStdHandle, ReadConsoleW, SetConsoleCtrlHandler, SetConsoleMode,
    CTRL_BREAK_EVENT, CTRL_C_EVENT, ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT,
    STD_INPUT_HANDLE,
};

/// Set when Ctrl+C or Ctrl+Break arrives during `read_hidden`.
static CANCELLED: AtomicBool = AtomicBool::new(false);

/// Handles Ctrl+C while echo is off, so the default handler does not end the process and
/// leave the user's console without echo. `ReadConsoleW` then returns with nothing read.
unsafe extern "system" fn on_cancel(kind: u32) -> BOOL {
    if kind == CTRL_C_EVENT || kind == CTRL_BREAK_EVENT {
        CANCELLED.store(true, Ordering::SeqCst);
        return 1;
    }
    0
}

pub fn stdin_is_console() -> bool {
    let input = unsafe { GetStdHandle(STD_INPUT_HANDLE) };
    let mut mode = 0;
    !input.is_null()
        && input != INVALID_HANDLE_VALUE
        && unsafe { GetConsoleMode(input, &mut mode) } != 0
}

/// Reads one line with echo turned off. `Ok(None)` when the line is not a valid key;
/// `Err` of kind `Interrupted` when the user pressed Ctrl+C (the console mode is restored).
pub fn read_hidden() -> io::Result<Option<Secret>> {
    let input = unsafe { GetStdHandle(STD_INPUT_HANDLE) };
    let mut mode = 0;
    if unsafe { GetConsoleMode(input, &mut mode) } == 0 {
        return Err(io::Error::last_os_error());
    }
    CANCELLED.store(false, Ordering::SeqCst);
    unsafe { SetConsoleCtrlHandler(Some(on_cancel), 1) };
    let hidden = (mode & !ENABLE_ECHO_INPUT) | ENABLE_LINE_INPUT | ENABLE_PROCESSED_INPUT;
    if unsafe { SetConsoleMode(input, hidden) } == 0 {
        let error = io::Error::last_os_error();
        unsafe { SetConsoleCtrlHandler(Some(on_cancel), 0) };
        return Err(error);
    }
    let mut buffer = [0u16; 1_024];
    let mut read = 0;
    let succeeded = unsafe {
        ReadConsoleW(
            input,
            buffer.as_mut_ptr().cast(),
            buffer.len() as u32,
            &mut read,
            null(),
        )
    } != 0;
    let error = io::Error::last_os_error();
    unsafe {
        SetConsoleMode(input, mode);
        SetConsoleCtrlHandler(Some(on_cancel), 0);
    }
    // The handler runs on its own thread and may set the flag after ReadConsoleW returns,
    // but a cancelled read always comes back empty (Enter alone still reads "\r\n").
    let cancelled = CANCELLED.load(Ordering::SeqCst)
        || (succeeded && read == 0)
        || (!succeeded && error.raw_os_error() == Some(ERROR_OPERATION_ABORTED as i32));
    let line = Secret::new(String::from_utf16_lossy(
        &buffer[..(read as usize).min(buffer.len())],
    ));
    zero_wide(&mut buffer);
    if cancelled {
        return Err(io::Error::from(io::ErrorKind::Interrupted));
    }
    if !succeeded {
        return Err(error);
    }
    Ok(line.and_then(|line| Secret::from_input(line.expose())))
}
```

建立 `tray/src/mcp_config.rs`：

```rust
//! Registration commands for MCP clients. They name a key; they never contain one.

use crate::keys::name::KeyName;
use serde_json::{json, Value};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub const SERVER_NAME: &str = "gputw";

pub fn launcher_args(key: Option<&KeyName>) -> Vec<String> {
    let mut args = vec!["--stdio".to_owned()];
    if let Some(name) = key {
        args.push("--key".to_owned());
        args.push(name.to_string());
    }
    args
}

/// A PowerShell command for Codex. The single-quoted path keeps `$` and backticks literal.
/// The separator is quoted too: when `codex` resolves to npm's `codex.ps1` shim, PowerShell
/// would consume a bare `--` as its own end-of-parameters marker.
pub fn codex_command(launcher: &Path, key: Option<&KeyName>) -> String {
    let _ = (launcher, key);
    String::new()
}

pub fn json_config(launcher: &Path, key: Option<&KeyName>) -> Value {
    json!({
        "mcpServers": {
            "gputw": {
                "command": launcher.display().to_string(),
                "args": launcher_args(key),
            }
        }
    })
}

/// Both paths should come from `normalize` so 8.3 names and `\\?\` prefixes compare equal.
pub fn is_temporary(path: &Path, temp_dirs: &[PathBuf]) -> bool {
    let _ = (path, temp_dirs);
    false
}

pub fn normalize(path: &Path) -> PathBuf {
    let resolved = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let text = resolved.to_string_lossy();
    PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text))
}

pub fn temp_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = ["TEMP", "TMP"]
        .into_iter()
        .filter_map(env::var_os)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .collect();
    dirs.push(env::temp_dir());
    dirs.into_iter().map(|dir| normalize(&dir)).collect()
}

/// True when the package runs from a temporary folder, such as a zip opened in Explorer.
pub fn in_temporary_folder(path: &Path) -> bool {
    is_temporary(&normalize(path), &temp_dirs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn school() -> KeyName {
        KeyName::parse("school").unwrap()
    }

    #[test]
    fn codex_commands_name_the_key_but_never_contain_it() {
        let launcher = Path::new(r"C:\Tools\GPUtw-MCP\gputw-mcp.exe");
        assert_eq!(
            codex_command(launcher, Some(&school())),
            r"codex mcp add gputw '--' 'C:\Tools\GPUtw-MCP\gputw-mcp.exe' --stdio --key school"
        );
        assert_eq!(
            codex_command(launcher, None),
            r"codex mcp add gputw '--' 'C:\Tools\GPUtw-MCP\gputw-mcp.exe' --stdio"
        );
        assert_eq!(
            codex_command(Path::new(r"C:\O'Neil\gputw-mcp.exe"), None),
            r"codex mcp add gputw '--' 'C:\O''Neil\gputw-mcp.exe' --stdio"
        );
    }

    #[test]
    fn json_configuration_lists_the_arguments() {
        let config = json_config(Path::new(r"C:\Tools\gputw-mcp.exe"), Some(&school()));
        assert_eq!(config["mcpServers"]["gputw"]["command"], r"C:\Tools\gputw-mcp.exe");
        assert_eq!(
            config["mcpServers"]["gputw"]["args"],
            json!(["--stdio", "--key", "school"])
        );
    }

    #[test]
    fn temporary_folders_are_detected_case_insensitively() {
        let temp = [PathBuf::from(r"C:\Users\me\AppData\Local\Temp\")];
        assert!(is_temporary(
            Path::new(r"c:\users\ME\appdata\local\temp\Temp1_GPUtw-MCP.zip\GPUtw-MCP\gputw-mcp.exe"),
            &temp
        ));
        assert!(!is_temporary(Path::new(r"C:\Tools\GPUtw-MCP\gputw-mcp.exe"), &temp));
        assert!(!is_temporary(Path::new(r"C:\Users\me\AppData\Local\Temporary\x.exe"), &temp));
    }
}
```

把 `tray/src/cli/mod.rs` 整檔換成：

```rust
//! `gputw-mcp-cli.exe`: console commands for keys and connections.

pub mod keys;
#[cfg(test)]
mod testing;

use crate::args;
use crate::clock::{Clock, SystemClock};
use crate::connections::{self, Connection};
use crate::console;
use crate::data::DataDir;
use crate::gui::dialogs;
use crate::keys::legacy::{LegacyEnv, UserEnvironment};
use crate::keys::manager::{KeyError, KeyManager};
use crate::keys::name::KeyName;
use crate::keys::probe::{GpuTwProber, Prober};
use crate::keys::resolve;
use crate::keys::secret::Secret;
use crate::keys::vault::{self, CredentialVault, Vault};
use crate::mcp_config;
use crate::text::{fill, t};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::ptr::null_mut;

pub const SCHEMA_VERSION: u64 = 1;
const MAX_STDIN: u64 = 4_096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Exit {
    Success = 0,
    Error = 1,
    Usage = 2,
    NotFound = 3,
    Rejected = 4,
    Unreachable = 5,
    Cancelled = 6,
}

#[derive(Debug)]
pub struct Failure {
    pub exit: Exit,
    pub code: &'static str,
    pub message: String,
}

impl Failure {
    pub fn usage(message: impl Into<String>) -> Self {
        Self {
            exit: Exit::Usage,
            code: "usage",
            message: message.into(),
        }
    }

    pub fn error(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            exit: Exit::Error,
            code,
            message: message.into(),
        }
    }

    pub fn not_found(name: &KeyName) -> Self {
        Self {
            exit: Exit::NotFound,
            code: "not-found",
            message: KeyError::NotFound(name.clone()).to_string(),
        }
    }

    pub fn cancelled() -> Self {
        Self {
            exit: Exit::Cancelled,
            code: "cancelled",
            message: t().cli_cancelled.to_owned(),
        }
    }

    pub fn rejected() -> Self {
        Self {
            exit: Exit::Rejected,
            code: "rejected",
            message: t().cli_key_rejected_not_saved.to_owned(),
        }
    }

    pub fn io(error: io::Error) -> Self {
        let code = if vault::is_unavailable(&error) {
            "vault-unavailable"
        } else {
            "io"
        };
        Self::error(code, KeyError::Io(error).to_string())
    }

    pub fn key(error: KeyError) -> Self {
        match error {
            KeyError::NotFound(name) => Self::not_found(&name),
            KeyError::Exists(_) => Self::error("exists", error.to_string()),
            KeyError::Io(error) => Self::io(error),
        }
    }
}

pub struct Report {
    pub exit: Exit,
    pub json: Value,
    pub text: String,
    pub warnings: Vec<String>,
}

impl Report {
    pub fn new(json: Value, text: impl Into<String>) -> Self {
        Self {
            exit: Exit::Success,
            json,
            text: text.into(),
            warnings: Vec::new(),
        }
    }

    pub fn warn(mut self, warning: impl Into<String>) -> Self {
        self.warnings.push(warning.into());
        self
    }

    pub fn with_exit(mut self, exit: Exit) -> Self {
        self.exit = exit;
        self
    }
}

pub trait Prompt {
    /// `Ok(None)` when the person cancelled; `ErrorKind::InvalidData` when the input is not a key.
    fn secret(&mut self, name: &KeyName, from_stdin: bool) -> io::Result<Option<Secret>>;
    /// `None` when there is no interactive console to ask on.
    fn confirm(&mut self, question: &str) -> Option<bool>;
}

fn invalid_key_input() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, t().key_input_invalid)
}

/// `--stdin`, then a hidden console prompt, then a masked window when there is no console,
/// so an AI assistant can run the command without seeing the key.
pub struct ConsolePrompt;

impl Prompt for ConsolePrompt {
    fn secret(&mut self, name: &KeyName, from_stdin: bool) -> io::Result<Option<Secret>> {
        if from_stdin {
            let mut input = String::new();
            io::stdin().lock().take(MAX_STDIN).read_to_string(&mut input)?;
            let raw = Secret::new(input).ok_or_else(invalid_key_input)?;
            return Secret::from_input(raw.expose())
                .map(Some)
                .ok_or_else(invalid_key_input);
        }
        if console::stdin_is_console() {
            let mut err = io::stderr();
            let _ = write!(err, "{}", fill(t().cli_enter_secret, &[("name", name.as_str())]));
            let _ = err.flush();
            let secret = console::read_hidden();
            let _ = writeln!(err);
            return match secret {
                // Ctrl+C: the user cancelled, so the command exits with code 6.
                Err(error) if error.kind() == io::ErrorKind::Interrupted => Ok(None),
                secret => secret?.map(Some).ok_or_else(invalid_key_input),
            };
        }
        Ok(dialogs::prompt_secret(null_mut(), name))
    }

    fn confirm(&mut self, question: &str) -> Option<bool> {
        if !console::stdin_is_console() {
            return None;
        }
        let mut err = io::stderr();
        let _ = write!(err, "{question}");
        let _ = err.flush();
        let mut answer = String::new();
        io::stdin().read_line(&mut answer).ok()?;
        Some(matches!(
            answer.trim().to_ascii_lowercase().as_str(),
            "y" | "yes"
        ))
    }
}

pub struct Context<'a> {
    pub vault: &'a dyn Vault,
    pub prober: &'a dyn Prober,
    pub clock: &'a dyn Clock,
    pub dir: &'a DataDir,
    pub legacy: &'a dyn LegacyEnv,
    pub prompt: &'a mut dyn Prompt,
    pub connections: &'a dyn Fn() -> Vec<Connection>,
    pub client_env: &'a dyn Fn() -> Option<Secret>,
    /// `gputw-mcp.exe` next to this CLI, for registration commands.
    pub launcher: PathBuf,
    pub in_temp: bool,
}

impl Context<'_> {
    pub fn manager(&self) -> KeyManager<'_> {
        KeyManager {
            vault: self.vault,
            prober: self.prober,
            clock: self.clock,
            dir: self.dir,
        }
    }
}

#[derive(Default)]
pub struct Parsed {
    pub positional: Vec<String>,
    values: BTreeMap<String, String>,
    switches: BTreeSet<String>,
}

impl Parsed {
    pub fn value(&self, flag: &str) -> Option<&str> {
        self.values.get(flag).map(String::as_str)
    }

    pub fn switch(&self, flag: &str) -> bool {
        self.switches.contains(flag)
    }
}

pub fn parse(args: &[String], value_flags: &[&str], switches: &[&str]) -> Result<Parsed, Failure> {
    let mut parsed = Parsed::default();
    let mut items = args.iter();
    while let Some(arg) = items.next() {
        if value_flags.contains(&arg.as_str()) {
            let value = items
                .next()
                .ok_or_else(|| Failure::usage(fill(t().cli_missing_value, &[("flag", arg)])))?;
            parsed.values.insert(arg.clone(), value.clone());
        } else if switches.contains(&arg.as_str()) {
            parsed.switches.insert(arg.clone());
        } else if arg.starts_with("--") {
            return Err(Failure::usage(fill(t().cli_unknown_flag, &[("flag", arg)])));
        } else {
            parsed.positional.push(arg.clone());
        }
    }
    Ok(parsed)
}

pub fn with_schema(value: Value) -> Value {
    let mut object = Map::new();
    object.insert("schemaVersion".to_owned(), json!(SCHEMA_VERSION));
    if let Value::Object(fields) = value {
        object.extend(fields);
    }
    Value::Object(object)
}

pub fn run(args: Vec<OsString>, cx: &mut Context, out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let json = args.iter().any(|arg| arg == "--json");
    let result = if args::contains_secret(&args) {
        Err(Failure::usage(t().secret_argument))
    } else {
        match args
            .into_iter()
            .map(OsString::into_string)
            .collect::<Result<Vec<_>, _>>()
        {
            Ok(mut words) => {
                words.retain(|word| word != "--json");
                dispatch(&words, cx)
            }
            Err(_) => Err(Failure::usage(t().cli_usage)),
        }
    };
    emit(result, json, out, err)
}

fn dispatch(words: &[String], cx: &mut Context) -> Result<Report, Failure> {
    match words.split_first() {
        Some((command, rest)) if command == "key" => keys::run(rest, cx),
        Some((command, rest)) if command == "connections" => keys::connections(rest, cx),
        Some((command, _)) if command == "--stdio" => Err(Failure::usage(t().cli_no_stdio)),
        Some((command, [])) if command == "--version" => {
            let version = env!("CARGO_PKG_VERSION");
            Ok(Report::new(
                json!({ "version": version }),
                format!("GPUtw MCP CLI for Windows {version}"),
            ))
        }
        _ => Err(Failure::usage(t().cli_usage)),
    }
}

fn emit(result: Result<Report, Failure>, json: bool, out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    match result {
        Ok(report) => {
            for warning in &report.warnings {
                let _ = writeln!(err, "{warning}");
            }
            if json {
                let _ = writeln!(out, "{}", with_schema(report.json));
            } else if !report.text.is_empty() {
                let _ = writeln!(out, "{}", report.text);
            }
            report.exit
        }
        Err(failure) => {
            if json {
                let error = json!({ "error": { "code": failure.code, "message": failure.message } });
                let _ = writeln!(out, "{}", with_schema(error));
            }
            let _ = writeln!(err, "gputw-mcp-cli: {}", failure.message);
            failure.exit
        }
    }
}

pub fn main(args: Vec<OsString>) -> u8 {
    let mut out = io::stdout().lock();
    let mut err = io::stderr().lock();
    let services =
        CredentialVault::current().and_then(|vault| DataDir::user().map(|dir| (vault, dir)));
    let (vault, dir) = match services {
        Ok(services) => services,
        Err(error) => {
            let _ = writeln!(err, "gputw-mcp-cli: {error}");
            return Exit::Error as u8;
        }
    };
    let mut prompt = ConsolePrompt;
    let list = || connections::list().unwrap_or_default();
    let launcher = env::current_exe()
        .map(|path| path.with_file_name("gputw-mcp.exe"))
        .unwrap_or_default();
    let mut cx = Context {
        vault: &vault,
        prober: &GpuTwProber,
        clock: &SystemClock,
        dir: &dir,
        legacy: &UserEnvironment,
        prompt: &mut prompt,
        connections: &list,
        client_env: &resolve::client_env,
        in_temp: mcp_config::in_temporary_folder(&launcher),
        launcher,
    };
    run(args, &mut cx, &mut out, &mut err) as u8
}

#[cfg(test)]
mod tests {
    use super::testing::Harness;
    use super::Exit;

    #[test]
    fn secret_arguments_are_refused_without_echo() {
        let mut harness = Harness::create();
        let outcome = harness.run(&["key", "add", "x", "gputw_live_secret123"]);
        assert_eq!(outcome.exit, Exit::Usage);
        assert_eq!(outcome.json["schemaVersion"], 1);
        assert_eq!(outcome.json["error"]["code"], "usage");
        assert!(!outcome.stderr.contains("secret123"));
        assert!(!outcome.json.to_string().contains("secret123"));
    }

    #[test]
    fn stdio_and_unknown_options_are_usage_errors() {
        let mut harness = Harness::create();
        assert_eq!(harness.run(&["--stdio"]).exit, Exit::Usage);
        assert_eq!(harness.run(&["key", "list", "--bogus"]).exit, Exit::Usage);
        assert_eq!(harness.run(&["nothing"]).exit, Exit::Usage);
    }

    #[test]
    fn version_reports_the_package_version() {
        let outcome = Harness::create().run(&["--version"]);
        assert_eq!(outcome.exit, Exit::Success);
        assert_eq!(outcome.json["version"], env!("CARGO_PKG_VERSION"));
    }
}
```

建立 `tray/src/cli/testing.rs`：

```rust
//! An in-memory CLI context for tests.

use super::{run, Context, Exit, Prompt};
use crate::clock::{Date, FixedClock};
use crate::connections::Connection;
use crate::data::TestDir;
use crate::keys::legacy::FakeLegacy;
use crate::keys::name::KeyName;
use crate::keys::probe::{FixedProber, Probe};
use crate::keys::secret::Secret;
use crate::keys::vault::MemoryVault;
use serde_json::Value;
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;

#[derive(Default)]
pub struct ScriptedPrompt {
    /// Popped from the end for each key prompt; an empty list means the person cancelled.
    pub secrets: Vec<String>,
    pub confirm: Option<bool>,
    pub asked: usize,
}

impl Prompt for ScriptedPrompt {
    fn secret(&mut self, _name: &KeyName, _from_stdin: bool) -> io::Result<Option<Secret>> {
        self.asked += 1;
        match self.secrets.pop() {
            None => Ok(None),
            Some(raw) => Secret::from_input(&raw)
                .map(Some)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid key")),
        }
    }

    fn confirm(&mut self, _question: &str) -> Option<bool> {
        self.confirm
    }
}

pub struct Outcome {
    pub exit: Exit,
    pub json: Value,
    pub stderr: String,
}

pub struct Harness {
    pub vault: MemoryVault,
    pub prober: FixedProber,
    pub clock: FixedClock,
    pub dir: TestDir,
    pub legacy: FakeLegacy,
    pub prompt: ScriptedPrompt,
    pub connections: Vec<Connection>,
    pub client_env: Option<String>,
    pub in_temp: bool,
}

impl Harness {
    pub fn create() -> Self {
        Self {
            vault: MemoryVault::default(),
            prober: FixedProber::returning(Probe::Valid),
            clock: FixedClock::at(Date::new(2026, 12, 8).unwrap()),
            dir: TestDir::create(),
            legacy: FakeLegacy::default(),
            prompt: ScriptedPrompt::default(),
            connections: Vec::new(),
            client_env: None,
            in_temp: false,
        }
    }

    /// Runs `gputw-mcp-cli --json <args>`.
    pub fn run(&mut self, args: &[&str]) -> Outcome {
        let connections = self.connections.clone();
        let list = move || connections.clone();
        let environment = self.client_env.clone();
        let client_env = move || environment.clone().and_then(Secret::new);
        let mut cx = Context {
            vault: &self.vault,
            prober: &self.prober,
            clock: &self.clock,
            dir: &self.dir.dir,
            legacy: &self.legacy,
            prompt: &mut self.prompt,
            connections: &list,
            client_env: &client_env,
            launcher: PathBuf::from(r"C:\Tools\GPUtw-MCP\gputw-mcp.exe"),
            in_temp: self.in_temp,
        };
        let mut arguments = vec![OsString::from("--json")];
        arguments.extend(args.iter().map(OsString::from));
        let mut out = Vec::new();
        let mut err = Vec::new();
        let exit = run(arguments, &mut cx, &mut out, &mut err);
        Outcome {
            exit,
            json: serde_json::from_slice(&out).unwrap_or(Value::Null),
            stderr: String::from_utf8_lossy(&err).into_owned(),
        }
    }

    /// `key add <name> <extra…>` answering the prompt with `secret`.
    pub fn add(&mut self, name: &str, secret: &str, extra: &[&str]) -> Outcome {
        self.prompt.secrets.push(secret.to_owned());
        let mut args = vec!["key", "add", name];
        args.extend_from_slice(extra);
        self.run(&args)
    }
}
```

建立 `tray/src/cli/keys.rs`，先放輔助函式、指令骨架與測試：

```rust
//! `key …` and `connections`.

use super::{parse, Context, Failure, Parsed, Report};
use crate::clock::{filetime_to_unix, format_local, Date};
use crate::connections;
use crate::keys::manager::{KeyError, NewKey, DAILY_PROBE_AGE};
use crate::keys::name::KeyName;
use crate::keys::probe::Probe;
use crate::keys::status::KeyState;
use crate::text::{fill, t};
use serde_json::{json, Value};
use std::io;

pub fn run(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let Some((command, rest)) = args.split_first() else {
        return Err(Failure::usage(t().cli_usage));
    };
    match command.as_str() {
        "list" => list(rest, cx),
        "add" => store(rest, cx, false),
        "rotate" => store(rest, cx, true),
        _ => Err(Failure::usage(t().cli_usage)),
    }
}

pub(super) fn key_name(text: &str) -> Result<KeyName, Failure> {
    KeyName::parse(text).ok_or_else(|| Failure::usage(t().invalid_key_name))
}

pub(super) fn extra_argument(argument: &str) -> Failure {
    Failure::usage(fill(t().cli_extra_arguments, &[("argument", argument)]))
}

pub(super) fn one_name(parsed: &Parsed) -> Result<KeyName, Failure> {
    match parsed.positional.as_slice() {
        [name] => key_name(name),
        [] => Err(Failure::usage(t().cli_missing_name)),
        [_, extra, ..] => Err(extra_argument(extra)),
    }
}

pub(super) fn no_positional(parsed: &Parsed) -> Result<(), Failure> {
    match parsed.positional.first() {
        Some(extra) => Err(extra_argument(extra)),
        None => Ok(()),
    }
}

pub(super) fn parse_expiry(text: &str) -> Result<Option<Date>, Failure> {
    if text == "never" {
        return Ok(None);
    }
    Date::parse(text)
        .map(Some)
        .ok_or_else(|| Failure::usage(t().cli_bad_date))
}

fn list(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let _ = (args, cx, DAILY_PROBE_AGE);
    Err(Failure::usage(t().cli_usage))
}

fn store(args: &[String], cx: &mut Context, replace: bool) -> Result<Report, Failure> {
    let _ = (args, cx, replace);
    Err(Failure::usage(t().cli_usage))
}

pub fn connections(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let _ = (args, cx);
    Err(Failure::usage(t().cli_usage))
}

#[cfg(test)]
mod tests {
    use crate::cli::testing::Harness;
    use crate::cli::Exit;
    use crate::connections::Connection;
    use crate::keys::name::KeyName;
    use crate::keys::probe::Probe;
    use crate::keys::resolve::KeySource;
    use crate::text::{fill, t};

    #[test]
    fn added_keys_are_listed_by_their_tail_only() {
        let mut harness = Harness::create();
        let added = harness.add("school", "gputw_live_aaaabbbb1111", &["--default"]);
        assert_eq!(added.exit, Exit::Success);
        assert_eq!(added.json["name"], "school");
        assert_eq!(added.json["default"], true);
        assert_eq!(added.json["status"], "valid");
        assert_eq!(added.json["tail"], "1111");
        let listed = harness.run(&["key", "list"]);
        assert_eq!(listed.exit, Exit::Success);
        let key = &listed.json["keys"][0];
        assert_eq!((key["name"].as_str(), key["tail"].as_str()), (Some("school"), Some("1111")));
        assert_eq!(key["expires"], serde_json::Value::Null);
        assert!(!listed.json.to_string().contains("aaaabbbb"));
    }

    #[test]
    fn rejected_keys_are_saved_only_with_no_check() {
        let mut harness = Harness::create();
        harness.prober.result.set(Probe::Rejected);
        let refused = harness.add("school", "gputw_live_aaaa1111", &[]);
        assert_eq!(refused.exit, Exit::Rejected);
        assert_eq!(refused.json["error"]["code"], "rejected");
        assert_eq!(harness.run(&["key", "list"]).json["keys"], serde_json::json!([]));
        let saved = harness.add("school", "gputw_live_aaaa1111", &["--no-check"]);
        assert_eq!(saved.exit, Exit::Success);
        assert_eq!(saved.json["status"], "unchecked");
        assert_eq!(harness.prober.calls.get(), 1);
    }

    #[test]
    fn unreachable_gputw_saves_the_key_unchecked_with_a_warning() {
        let mut harness = Harness::create();
        harness.prober.result.set(Probe::Unreachable);
        let saved = harness.add("school", "gputw_live_aaaa1111", &["--default"]);
        assert_eq!(saved.exit, Exit::Success);
        assert_eq!(saved.json["status"], "unchecked");
        assert!(saved
            .stderr
            .contains(&fill(t().cli_saved_unchecked, &[("name", "school")])));
    }

    #[test]
    fn add_refuses_duplicates_and_rotate_requires_a_key() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &[]);
        let duplicate = harness.add("school", "gputw_live_bbbb2222", &[]);
        assert_eq!(duplicate.exit, Exit::Error);
        assert_eq!(duplicate.json["error"]["code"], "exists");
        harness.prompt.secrets.push("gputw_live_cccc3333".into());
        let missing = harness.run(&["key", "rotate", "other"]);
        assert_eq!(missing.exit, Exit::NotFound);
    }

    #[test]
    fn rotation_replaces_the_key_and_sets_the_new_expiry() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &[]);
        harness.prompt.secrets.push("gputw_live_dddd4444".into());
        let rotated = harness.run(&["key", "rotate", "school", "--expires", "2027-01-31"]);
        assert_eq!(rotated.exit, Exit::Success);
        assert_eq!(rotated.json["tail"], "4444");
        let key = &harness.run(&["key", "list"]).json["keys"][0];
        assert_eq!(key["expires"], "2027-01-31");
    }

    #[test]
    fn cancelled_and_invalid_input_exit_without_saving() {
        let mut harness = Harness::create();
        assert_eq!(harness.run(&["key", "add", "school"]).exit, Exit::Cancelled);
        let invalid = harness.add("school", "gputw_live_金鑰", &[]);
        assert_eq!(invalid.exit, Exit::Error);
        assert_eq!(invalid.json["error"]["code"], "invalid-input");
        assert_eq!(harness.run(&["key", "list"]).json["keys"], serde_json::json!([]));
    }

    #[test]
    fn bad_names_and_dates_fail_before_asking_for_the_key() {
        let mut harness = Harness::create();
        assert_eq!(harness.run(&["key", "add", "Bad Name"]).exit, Exit::Usage);
        assert_eq!(
            harness.run(&["key", "add", "school", "--expires", "2026-02-30"]).exit,
            Exit::Usage
        );
        assert_eq!(harness.run(&["key", "add", "school", "extra"]).exit, Exit::Usage);
        assert_eq!(harness.prompt.asked, 0);
    }

    #[test]
    fn hint_appears_when_no_default_key_exists() {
        let mut harness = Harness::create();
        let added = harness.add("school", "gputw_live_aaaa1111", &[]);
        assert!(added
            .stderr
            .contains(&fill(t().cli_hint_default, &[("name", "school")])));
    }

    #[test]
    fn connections_are_listed_and_counted_per_key() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &["--default"]);
        harness.connections = vec![Connection {
            pid: 42,
            created: 116_444_736_000_000_000 + 10_000_000,
            client: "codex.exe".into(),
            key: KeyName::parse("school"),
            source: KeySource::Flag,
        }];
        let listed = harness.run(&["connections"]);
        assert_eq!(listed.exit, Exit::Success);
        let connection = &listed.json["connections"][0];
        assert_eq!(connection["pid"], 42);
        assert_eq!(connection["key"], "school");
        assert_eq!(connection["source"], "flag");
        assert_eq!(connection["startedAt"], 1);
        assert_eq!(harness.run(&["key", "list"]).json["keys"][0]["connections"], 1);
    }
}
```

在 `tray/src/lib.rs` 確認已有 `pub mod cli;`。

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml cli mcp_config`
Expected: `cli::keys` 的測試與 `mcp_config` 的 `codex_commands_name_the_key_but_never_contain_it`、`temporary_folders_are_detected_case_insensitively` FAIL；`cli::tests` 3 個 PASS。

- [ ] **Step 3: 實作**

在 `tray/src/mcp_config.rs` 把 `codex_command` 與 `is_temporary` 換成：

```rust
pub fn codex_command(launcher: &Path, key: Option<&KeyName>) -> String {
    let path = launcher.display().to_string().replace('\'', "''");
    format!(
        "codex mcp add {SERVER_NAME} '--' '{path}' {}",
        launcher_args(key).join(" ")
    )
}
```

```rust
pub fn is_temporary(path: &Path, temp_dirs: &[PathBuf]) -> bool {
    let path = path.to_string_lossy().to_lowercase();
    temp_dirs.iter().any(|dir| {
        let dir = dir.to_string_lossy().trim_end_matches('\\').to_lowercase();
        !dir.is_empty() && path.starts_with(&format!("{dir}\\"))
    })
}
```

在 `tray/src/cli/keys.rs` 把 `list`、`store`、`connections` 換成：

```rust
fn list(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &["--check"])?;
    no_positional(&parsed)?;
    let manager = cx.manager();
    if parsed.switch("--check") {
        manager.check_all(Some(DAILY_PROBE_AGE)).map_err(Failure::io)?;
    }
    let entries = manager.list().map_err(Failure::io)?;
    let active = (cx.connections)();
    let text = t();
    let keys: Vec<Value> = entries
        .iter()
        .map(|entry| {
            json!({
                "name": entry.name.as_str(),
                "default": entry.is_default,
                "tail": entry.tail,
                "expires": entry.expires.map(|date| date.to_string()),
                "status": entry.state.as_str(),
                "daysLeft": entry.state.days_left(),
                "checkedAt": entry.checked_at,
                "connections": connections::count_for(&active, &entry.name),
            })
        })
        .collect();
    let lines: Vec<String> = entries
        .iter()
        .map(|entry| {
            format!(
                "{} | {} | {} | {} | …{} | {}",
                entry.name,
                if entry.is_default { text.cli_default_mark } else { "" },
                entry
                    .expires
                    .map_or_else(|| text.never_expires.to_owned(), |date| date.to_string()),
                entry.state.label(text),
                entry.tail,
                connections::count_for(&active, &entry.name),
            )
        })
        .collect();
    let human = if lines.is_empty() {
        text.cli_no_keys.to_owned()
    } else {
        format!("{}\n{}", text.cli_list_header, lines.join("\n"))
    };
    Ok(Report::new(json!({ "keys": keys }), human))
}

fn store(args: &[String], cx: &mut Context, replace: bool) -> Result<Report, Failure> {
    let parsed = parse(args, &["--expires"], &["--default", "--stdin", "--no-check"])?;
    let name = one_name(&parsed)?;
    let expires = match parsed.value("--expires") {
        Some(text) => parse_expiry(text)?,
        None => None,
    };
    let exists = cx.manager().exists(&name).map_err(Failure::io)?;
    if exists && !replace {
        return Err(Failure::key(KeyError::Exists(name)));
    }
    if !exists && replace {
        return Err(Failure::not_found(&name));
    }
    let secret = match cx.prompt.secret(&name, parsed.switch("--stdin")) {
        Ok(Some(secret)) => secret,
        Ok(None) => return Err(Failure::cancelled()),
        Err(error) if error.kind() == io::ErrorKind::InvalidData => {
            return Err(Failure::error("invalid-input", t().key_input_invalid))
        }
        Err(error) => return Err(Failure::io(error)),
    };
    let manager = cx.manager();
    let probe = (!parsed.switch("--no-check")).then(|| manager.probe(&secret));
    if probe == Some(Probe::Rejected) {
        return Err(Failure::rejected());
    }
    let tail = secret.tail();
    let key = NewKey {
        name: name.clone(),
        secret,
        expires,
        make_default: parsed.switch("--default"),
    };
    manager.save_key(key, probe, replace).map_err(Failure::key)?;
    let entries = manager.list().map_err(Failure::io)?;
    let has_default = entries.iter().any(|entry| entry.is_default);
    let entry = entries.iter().find(|entry| entry.name == name);
    let is_default = entry.is_some_and(|entry| entry.is_default);
    let state = entry.map_or(KeyState::Unchecked, |entry| entry.state);
    let text = t();
    let template = if replace {
        text.cli_key_rotated
    } else {
        text.cli_key_added
    };
    let mut report = Report::new(
        json!({
            "name": name.as_str(),
            "default": is_default,
            "status": state.as_str(),
            "tail": tail,
        }),
        fill(template, &[("name", name.as_str()), ("tail", &tail)]),
    );
    if probe == Some(Probe::Unreachable) {
        report = report.warn(fill(text.cli_saved_unchecked, &[("name", name.as_str())]));
    }
    if !has_default {
        report = report.warn(fill(text.cli_hint_default, &[("name", name.as_str())]));
    }
    Ok(report)
}

pub fn connections(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &[])?;
    no_positional(&parsed)?;
    let active = (cx.connections)();
    let text = t();
    let offset = cx.clock.utc_offset();
    let rows: Vec<Value> = active
        .iter()
        .map(|connection| {
            json!({
                "pid": connection.pid,
                "client": connection.client,
                "key": connection.key.as_ref().map(KeyName::as_str),
                "source": connection.source.as_str(),
                "startedAt": filetime_to_unix(connection.created),
            })
        })
        .collect();
    let lines: Vec<String> = active
        .iter()
        .map(|connection| {
            let client = if connection.client.is_empty() {
                text.unknown_client_name
            } else {
                connection.client.as_str()
            };
            format!(
                "{} | {} | {} | {} | {}",
                connection.pid,
                client,
                connection.key.as_ref().map_or("", KeyName::as_str),
                connection.source.label(text),
                format_local(filetime_to_unix(connection.created), offset),
            )
        })
        .collect();
    let human = if lines.is_empty() {
        text.cli_no_connections.to_owned()
    } else {
        format!("{}\n{}", text.cli_connections_header, lines.join("\n"))
    };
    Ok(Report::new(json!({ "connections": rows }), human))
}
```

- [ ] **Step 4: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml`
Expected: 全部 PASS（`cli::keys` 9 個、`cli::tests` 3 個、`mcp_config` 3 個）。

- [ ] **Step 5: 檢查**

Run：三個 Global Constraints 檢查指令（先 fmt）。

- [ ] **Step 6: 手動確認三種金鑰輸入方式**

```powershell
cargo +1.91.0 build --locked --manifest-path tray/Cargo.toml
$env:GPUTW_MCP_INSTANCE = 'manual-cli'
$cli = (Resolve-Path tray/target/debug/gputw-mcp-cli.exe).Path
& $cli key add console --no-check
'gputw_live_stdin_0001' | & $cli key add piped --stdin --no-check --json
'' | & $cli key add windowed --no-check
& $cli key list
# `key remove` arrives in Task 18; delete the test credentials directly.
foreach ($name in 'console', 'piped', 'windowed') { cmdkey "/delete:GPUtw MCP.manual-cli/key/$name" }
Remove-Item Env:GPUTW_MCP_INSTANCE
Remove-Item -Recurse -Force (Join-Path $env:LOCALAPPDATA 'GPUtw-MCP\manual-cli') -ErrorAction SilentlyContinue
```

Expected：第一個指令在主控台提示輸入且不回顯（另跑一次 `& $cli key add cancelled --no-check` 並按 Ctrl+C：結束碼 6，之後在同一個主控台輸入文字會正常回顯）；第二個直接儲存並印出含 `"tail":"0001"` 的 JSON；第三個（標準輸入是管線、沒有 `--stdin`）開出「輸入金鑰」視窗，輸入時下方顯示「已輸入：…（N 字元）」；`key list` 列出三支金鑰；三個 `cmdkey` 都回報刪除成功。

- [ ] **Step 7: Commit**

```powershell
git add tray/Cargo.toml tray/src/lib.rs tray/src/text.rs tray/src/console.rs tray/src/mcp_config.rs tray/src/cli/mod.rs tray/src/cli/keys.rs tray/src/cli/testing.rs
git commit -m "Add gputw-mcp-cli key list, add, rotate and connections" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 18: 其餘 CLI 指令

`key rename`、`remove`、`default`、`check`、`expires`、`command`、`resolve`、`import-env`。

**Files:**
- Modify: `tray/src/text.rs`, `tray/src/cli/keys.rs`

**Interfaces:**
- Consumes: Task 17 的 `Context`、`Report`、`Failure`、`Exit`、`parse`、`key_name`、`one_name`、`no_positional`、`parse_expiry`、`extra_argument`、`mcp_config::{codex_command, json_config}`；`resolve::{resolve, KeySource, ResolveError}`；`KeyManager` 方法；`Secret::tail`。
- Produces（JSON 物件另有 `"schemaVersion": 1`）：
  - `key rename <舊> <新>` → `{"name", "previous", "default": bool}`。
  - `key remove <名稱> [--yes]` → `{"removed", "wasDefault": bool}`；非互動又沒有 `--yes` 時結束碼 2，回答「否」時結束碼 6。
  - `key default [<名稱>|--clear]` → `{"default": name|null}`。
  - `key check [<名稱>|--all]` → `{"results": [{"name", "status", "probe"}]}`；任一支金鑰無效時結束碼 4，否則任一支無法連線時結束碼 5；沒有名稱又沒有預設金鑰時結束碼 2。
  - `key expires <名稱> <yyyy-mm-dd>|never` → `{"name", "expires": date|null}`。
  - `key command [<名稱>] [--client codex|json]` → `{"client": "codex", "command"}` 或 `{"client": "json", "config": {...}}`；執行檔位在暫存資料夾時多一則警告。
  - `key resolve [--key <名稱>]` → `{"source", "name": name|null, "tail": tail|null}`。
  - `key import-env [--name <名稱>] [--remove-env] [--no-check]` → `{"name", "default": bool, "removedEnv": bool}`；預設名稱 `imported`；沒有預設金鑰時把匯入的金鑰設為預設，讓原本靠環境變數的連線繼續有金鑰可用。
  - 新字串：`cli_renamed`、`cli_rename_update_clients`、`cli_rename_active`、`cli_confirm_remove`、`cli_remove_needs_yes`、`cli_removed`、`cli_removed_default`、`cli_default_is`、`cli_no_default`、`cli_default_set`、`cli_default_cleared`、`cli_check_result`、`probe_unreachable`、`cli_needs_default`、`cli_expiry_set`、`cli_unknown_client`、`cli_launcher_in_temp`、`cli_resolve_named`、`cli_resolve_unnamed`、`cli_no_legacy_key`、`cli_imported`、`cli_imported_default`、`cli_env_removed`。

- [ ] **Step 1: 寫測試**

在 `tray/src/text.rs` 的 `texts!` 最後加入：

```rust
    cli_renamed: "已將金鑰「{old}」改名為「{new}」。", "Renamed key “{old}” to “{new}”.";
    cli_rename_update_clients: "用 --key {old} 登錄的 MCP 用戶端要改成 --key {new}，否則下次連線會被拒絕。", "Change MCP clients registered with --key {old} to --key {new}; otherwise their next connection will be refused.";
    cli_rename_active: "目前有 {count} 個連線使用 --key {old}。", "{count} active connections use --key {old}.";
    cli_confirm_remove: "要從這台電腦移除金鑰「{name}」嗎？GPUtw 上的金鑰仍然有效。[y/N] ", "Remove key “{name}” from this computer? It stays valid on GPUtw. [y/N] ";
    cli_remove_needs_yes: "沒有互動式主控台，請加上 --yes 確認移除。", "No interactive console; add --yes to confirm the removal.";
    cli_removed: "已從這台電腦移除金鑰「{name}」。GPUtw 上的金鑰仍然有效，要停用請到 GPUtw 撤銷。", "Removed key “{name}” from this computer. It stays valid on GPUtw; revoke it there to disable it.";
    cli_removed_default: "移除的是預設金鑰。執行 gputw-mcp-cli key default <名稱> 指定新的預設金鑰。", "That was the default key. Run gputw-mcp-cli key default <name> to choose a new one.";
    cli_default_is: "預設金鑰：{name}", "Default key: {name}";
    cli_no_default: "尚未設定預設金鑰。", "No default key is set.";
    cli_default_set: "已將「{name}」設為預設金鑰。", "“{name}” is now the default key.";
    cli_default_cleared: "已清除預設金鑰。", "Cleared the default key.";
    cli_check_result: "{name}：{status}", "{name}: {status}";
    probe_unreachable: "無法連線 GPUtw", "Could not reach GPUtw";
    cli_needs_default: "尚未設定預設金鑰，請指定金鑰名稱或 --all。", "No default key is set; give a key name or --all.";
    cli_expiry_set: "金鑰「{name}」的到期日：{date}", "Expiry date for “{name}”: {date}";
    cli_unknown_client: "不支援的用戶端：{client}。請用 codex 或 json。", "Unsupported client: {client}. Use codex or json.";
    cli_launcher_in_temp: "gputw-mcp.exe 位在暫存資料夾。請先把整個 GPUtw-MCP 資料夾解壓縮到固定位置，再登錄到 AI 工具。", "gputw-mcp.exe is in a temporary folder. Extract the whole GPUtw-MCP folder to a permanent location before registering it with an AI tool.";
    cli_resolve_named: "--stdio 現在會使用具名金鑰「{name}」（{source}）。", "--stdio would use named key “{name}” ({source}).";
    cli_resolve_unnamed: "--stdio 現在會使用：{source}。", "--stdio would use: {source}.";
    cli_no_legacy_key: "使用者環境變數中沒有 GPUTW_API_KEY。", "There is no GPUTW_API_KEY user environment variable.";
    cli_imported: "已把 GPUTW_API_KEY 匯入為具名金鑰「{name}」。", "Imported GPUTW_API_KEY as named key “{name}”.";
    cli_imported_default: "它也成為預設金鑰。", "It is now also the default key.";
    cli_env_removed: "已刪除使用者環境變數 GPUTW_API_KEY。已開啟的程式可能仍保有舊值，重新開啟後生效。", "Deleted the GPUTW_API_KEY user environment variable. Programs that are already open may keep the old value until restarted.";
```

在 `tray/src/cli/keys.rs` 的 `mod tests` 裡加入：

```rust
    use crate::mcp_config::codex_command;
    use std::path::Path;

    #[test]
    fn rename_moves_the_default_and_reminds_about_clients() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &["--default"]);
        harness.connections = vec![Connection {
            pid: 7,
            created: 1,
            client: "codex.exe".into(),
            key: KeyName::parse("school"),
            source: KeySource::Flag,
        }];
        let renamed = harness.run(&["key", "rename", "school", "campus"]);
        assert_eq!(renamed.exit, Exit::Success);
        assert_eq!(renamed.json["name"], "campus");
        assert_eq!(renamed.json["previous"], "school");
        assert_eq!(renamed.json["default"], true);
        let values = [("old", "school"), ("new", "campus")];
        assert!(renamed.stderr.contains(&fill(t().cli_rename_update_clients, &values)));
        assert!(renamed
            .stderr
            .contains(&fill(t().cli_rename_active, &[("count", "1"), ("old", "school")])));
        assert_eq!(harness.run(&["key", "rename", "school", "x"]).exit, Exit::NotFound);
    }

    #[test]
    fn remove_needs_confirmation() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &["--default"]);
        assert_eq!(harness.run(&["key", "remove", "school"]).exit, Exit::Usage);
        harness.prompt.confirm = Some(false);
        assert_eq!(harness.run(&["key", "remove", "school"]).exit, Exit::Cancelled);
        let removed = harness.run(&["key", "remove", "school", "--yes"]);
        assert_eq!(removed.exit, Exit::Success);
        assert_eq!(removed.json["wasDefault"], true);
        assert!(removed.stderr.contains(t().cli_removed_default));
        assert_eq!(harness.run(&["key", "remove", "school", "--yes"]).exit, Exit::NotFound);
    }

    #[test]
    fn default_shows_sets_and_clears() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &[]);
        assert_eq!(harness.run(&["key", "default"]).json["default"], serde_json::Value::Null);
        assert_eq!(harness.run(&["key", "default", "school"]).json["default"], "school");
        assert_eq!(harness.run(&["key", "default"]).json["default"], "school");
        assert_eq!(harness.run(&["key", "default", "--clear"]).exit, Exit::Success);
        assert_eq!(harness.run(&["key", "default"]).json["default"], serde_json::Value::Null);
        assert_eq!(harness.run(&["key", "default", "missing"]).exit, Exit::NotFound);
    }

    #[test]
    fn check_reports_rejected_and_unreachable_keys() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &["--no-check"]);
        harness.add("lab", "gputw_live_bbbb2222", &["--no-check"]);
        assert_eq!(harness.run(&["key", "check"]).exit, Exit::Usage);
        harness.prober.result.set(Probe::Rejected);
        let rejected = harness.run(&["key", "check", "school"]);
        assert_eq!(rejected.exit, Exit::Rejected);
        assert_eq!(rejected.json["results"][0]["status"], "rejected");
        harness.prober.result.set(Probe::Unreachable);
        let unreachable = harness.run(&["key", "check", "--all"]);
        assert_eq!(unreachable.exit, Exit::Unreachable);
        assert_eq!(unreachable.json["results"].as_array().unwrap().len(), 2);
        assert_eq!(unreachable.json["results"][0]["probe"], "unreachable");
    }

    #[test]
    fn expiry_dates_can_be_set_and_cleared() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &[]);
        let set = harness.run(&["key", "expires", "school", "2027-01-31"]);
        assert_eq!(set.json["expires"], "2027-01-31");
        let cleared = harness.run(&["key", "expires", "school", "never"]);
        assert_eq!(cleared.json["expires"], serde_json::Value::Null);
        assert_eq!(harness.run(&["key", "expires", "school", "soon"]).exit, Exit::Usage);
    }

    #[test]
    fn registration_commands_never_contain_the_key() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &[]);
        let codex = harness.run(&["key", "command", "school"]);
        let launcher = Path::new(r"C:\Tools\GPUtw-MCP\gputw-mcp.exe");
        let name = KeyName::parse("school").unwrap();
        assert_eq!(codex.json["command"], codex_command(launcher, Some(&name)));
        assert!(!codex.json.to_string().contains("aaaa1111"));
        let json = harness.run(&["key", "command", "--client", "json"]);
        assert_eq!(json.json["config"]["mcpServers"]["gputw"]["args"], serde_json::json!(["--stdio"]));
        assert_eq!(harness.run(&["key", "command", "--client", "vim"]).exit, Exit::Usage);
        assert_eq!(harness.run(&["key", "command", "missing"]).exit, Exit::NotFound);
        harness.in_temp = true;
        assert!(harness
            .run(&["key", "command"])
            .stderr
            .contains(t().cli_launcher_in_temp));
    }

    #[test]
    fn resolve_explains_which_key_stdio_would_use() {
        let mut harness = Harness::create();
        assert_eq!(harness.run(&["key", "resolve"]).json["source"], "none");
        harness.add("school", "gputw_live_aaaa1111", &["--default"]);
        let default = harness.run(&["key", "resolve"]);
        assert_eq!((default.json["source"].as_str(), default.json["name"].as_str()), (Some("default"), Some("school")));
        assert_eq!(default.json["tail"], "1111");
        *harness.legacy.value.borrow_mut() = Some("gputw_live_regg4444".into());
        harness.client_env = Some("gputw_live_regg4444".into());
        assert_eq!(harness.run(&["key", "resolve"]).json["source"], "default");
        harness.client_env = Some("gputw_live_envv3333".into());
        assert_eq!(harness.run(&["key", "resolve"]).json["source"], "client-env");
        assert_eq!(harness.run(&["key", "resolve", "--key", "school"]).json["source"], "flag");
        assert_eq!(harness.run(&["key", "resolve", "--key", "missing"]).exit, Exit::NotFound);
    }

    #[test]
    fn import_env_creates_a_named_key_and_can_remove_the_variable() {
        let mut harness = Harness::create();
        assert_eq!(harness.run(&["key", "import-env"]).exit, Exit::NotFound);
        *harness.legacy.value.borrow_mut() = Some("gputw_live_bad\r\nX-Injected: 1".into());
        let invalid = harness.run(&["key", "import-env"]);
        assert_eq!(invalid.json["error"]["code"], "invalid-input");
        assert!(harness.run(&["key", "list"]).json["keys"].as_array().unwrap().is_empty());
        *harness.legacy.value.borrow_mut() = Some("  \"gputw_live_regg4444\"  ".into());
        let imported = harness.run(&["key", "import-env", "--remove-env"]);
        assert_eq!(imported.exit, Exit::Success);
        assert_eq!(imported.json["name"], "imported");
        assert_eq!(imported.json["default"], true);
        assert_eq!(imported.json["removedEnv"], true);
        assert!(harness.legacy.value.borrow().is_none());
        assert_eq!(harness.run(&["key", "list"]).json["keys"][0]["tail"], "4444");
    }
```

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml cli::keys`
Expected: 新增的 8 個測試 FAIL（指令回傳用法錯誤）。

- [ ] **Step 3: 實作**

在 `tray/src/cli/keys.rs`：

1. import 區換成：

```rust
use super::{parse, Context, Exit, Failure, Parsed, Report};
use crate::clock::{filetime_to_unix, format_local, Date};
use crate::connections;
use crate::keys::manager::{KeyError, NewKey, DAILY_PROBE_AGE};
use crate::keys::name::KeyName;
use crate::keys::probe::Probe;
use crate::keys::resolve::{self, KeySource, ResolveError};
use crate::keys::secret::Secret;
use crate::keys::status::KeyState;
use crate::mcp_config;
use crate::text::{fill, t};
use serde_json::{json, Value};
use std::io;

const IMPORTED_NAME: &str = "imported";
```

2. 把 `run` 的 `match` 換成：

```rust
    match command.as_str() {
        "list" => list(rest, cx),
        "add" => store(rest, cx, false),
        "rotate" => store(rest, cx, true),
        "rename" => rename(rest, cx),
        "remove" => remove(rest, cx),
        "default" => default_key(rest, cx),
        "check" => check(rest, cx),
        "expires" => expires(rest, cx),
        "command" => command_line(rest, cx),
        "resolve" => resolve_key(rest, cx),
        "import-env" => import_env(rest, cx),
        _ => Err(Failure::usage(t().cli_usage)),
    }
```

3. 在 `fn connections` 之前加入：

```rust
fn rename(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &[])?;
    let (old, new) = match parsed.positional.as_slice() {
        [old, new] => (key_name(old)?, key_name(new)?),
        [_, _, extra, ..] => return Err(extra_argument(extra)),
        _ => return Err(Failure::usage(t().cli_missing_name)),
    };
    let was_default = cx.manager().rename(&old, &new).map_err(Failure::key)?;
    let active = (cx.connections)()
        .into_iter()
        .filter(|connection| {
            connection.source == KeySource::Flag && connection.key.as_ref() == Some(&old)
        })
        .count();
    let text = t();
    let values = [("old", old.as_str()), ("new", new.as_str())];
    let mut report = Report::new(
        json!({ "name": new.as_str(), "previous": old.as_str(), "default": was_default }),
        fill(text.cli_renamed, &values),
    )
    .warn(fill(text.cli_rename_update_clients, &values));
    if active > 0 {
        report = report.warn(fill(
            text.cli_rename_active,
            &[("count", &active.to_string()), ("old", old.as_str())],
        ));
    }
    Ok(report)
}

fn remove(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &["--yes"])?;
    let name = one_name(&parsed)?;
    if !cx.manager().exists(&name).map_err(Failure::io)? {
        return Err(Failure::not_found(&name));
    }
    if !parsed.switch("--yes") {
        let question = fill(t().cli_confirm_remove, &[("name", name.as_str())]);
        match cx.prompt.confirm(&question) {
            None => return Err(Failure::usage(t().cli_remove_needs_yes)),
            Some(false) => return Err(Failure::cancelled()),
            Some(true) => {}
        }
    }
    let was_default = cx.manager().remove(&name).map_err(Failure::key)?;
    let text = t();
    let mut report = Report::new(
        json!({ "removed": name.as_str(), "wasDefault": was_default }),
        fill(text.cli_removed, &[("name", name.as_str())]),
    );
    if was_default {
        report = report.warn(text.cli_removed_default);
    }
    Ok(report)
}

fn default_key(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &["--clear"])?;
    let manager = cx.manager();
    let text = t();
    match (parsed.positional.as_slice(), parsed.switch("--clear")) {
        ([], false) => {
            let current = manager.default_key().map_err(Failure::io)?;
            let human = current.as_ref().map_or_else(
                || text.cli_no_default.to_owned(),
                |name| fill(text.cli_default_is, &[("name", name.as_str())]),
            );
            Ok(Report::new(
                json!({ "default": current.as_ref().map(KeyName::as_str) }),
                human,
            ))
        }
        ([], true) => {
            manager.set_default(None).map_err(Failure::key)?;
            Ok(Report::new(json!({ "default": null }), text.cli_default_cleared))
        }
        ([name], false) => {
            let name = key_name(name)?;
            manager.set_default(Some(&name)).map_err(Failure::key)?;
            Ok(Report::new(
                json!({ "default": name.as_str() }),
                fill(text.cli_default_set, &[("name", name.as_str())]),
            ))
        }
        ([_, extra, ..], _) => Err(extra_argument(extra)),
        ([_], true) => Err(Failure::usage(text.cli_usage)),
    }
}

fn check(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &["--all"])?;
    let manager = cx.manager();
    let text = t();
    let names: Vec<KeyName> = match (parsed.positional.as_slice(), parsed.switch("--all")) {
        ([name], false) => vec![key_name(name)?],
        ([], true) => manager.load().map_err(Failure::io)?.keys.into_keys().collect(),
        ([], false) => vec![manager
            .default_key()
            .map_err(Failure::io)?
            .ok_or_else(|| Failure::usage(text.cli_needs_default))?],
        ([_, extra, ..], _) => return Err(extra_argument(extra)),
        ([_], true) => return Err(Failure::usage(text.cli_usage)),
    };
    let mut exit = Exit::Success;
    let mut results = Vec::new();
    let mut lines = Vec::new();
    for name in names {
        let (state, probe) = manager.check(&name, None).map_err(Failure::key)?;
        let probe = probe.unwrap_or(Probe::Unreachable);
        match probe {
            Probe::Rejected => exit = Exit::Rejected,
            Probe::Unreachable if exit == Exit::Success => exit = Exit::Unreachable,
            _ => {}
        }
        let status = if probe == Probe::Unreachable {
            text.probe_unreachable.to_owned()
        } else {
            state.label(text)
        };
        lines.push(fill(
            text.cli_check_result,
            &[("name", name.as_str()), ("status", &status)],
        ));
        results.push(json!({
            "name": name.as_str(),
            "status": state.as_str(),
            "probe": probe.as_str(),
        }));
    }
    Ok(Report::new(json!({ "results": results }), lines.join("\n")).with_exit(exit))
}

fn expires(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &[])?;
    let (name, date) = match parsed.positional.as_slice() {
        [name, date] => (key_name(name)?, parse_expiry(date)?),
        [_, _, extra, ..] => return Err(extra_argument(extra)),
        _ => return Err(Failure::usage(t().cli_usage)),
    };
    cx.manager().set_expiry(&name, date).map_err(Failure::key)?;
    let text = t();
    let shown = date.map_or_else(|| text.never_expires.to_owned(), |date| date.to_string());
    Ok(Report::new(
        json!({ "name": name.as_str(), "expires": date.map(|date| date.to_string()) }),
        fill(text.cli_expiry_set, &[("name", name.as_str()), ("date", &shown)]),
    ))
}

fn command_line(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &["--client"], &[])?;
    let key = match parsed.positional.as_slice() {
        [] => None,
        [name] => Some(key_name(name)?),
        [_, extra, ..] => return Err(extra_argument(extra)),
    };
    if let Some(name) = &key {
        if !cx.manager().exists(name).map_err(Failure::io)? {
            return Err(Failure::not_found(name));
        }
    }
    let mut report = match parsed.value("--client").unwrap_or("codex") {
        "codex" => {
            let command = mcp_config::codex_command(&cx.launcher, key.as_ref());
            Report::new(json!({ "client": "codex", "command": command }), command)
        }
        "json" => {
            let config = mcp_config::json_config(&cx.launcher, key.as_ref());
            let pretty = serde_json::to_string_pretty(&config).unwrap_or_default();
            Report::new(json!({ "client": "json", "config": config }), pretty)
        }
        other => {
            return Err(Failure::usage(fill(t().cli_unknown_client, &[("client", other)])))
        }
    };
    if cx.in_temp {
        report = report.warn(t().cli_launcher_in_temp);
    }
    Ok(report)
}

fn resolve_key(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &["--key"], &[])?;
    no_positional(&parsed)?;
    let flag = parsed.value("--key").map(key_name).transpose()?;
    let default = cx.manager().default_key().map_err(Failure::io)?;
    let resolution = resolve::resolve(
        flag.as_ref(),
        (cx.client_env)(),
        default.as_ref(),
        cx.vault,
        cx.legacy,
    )
    .map_err(|error| match error {
        ResolveError::Missing(name) => Failure::not_found(&name),
        ResolveError::Unreadable(_, error) => Failure::io(error),
    })?;
    let text = t();
    let source = resolution.source.label(text);
    let human = match &resolution.name {
        Some(name) => fill(
            text.cli_resolve_named,
            &[("name", name.as_str()), ("source", source)],
        ),
        None => fill(text.cli_resolve_unnamed, &[("source", source)]),
    };
    Ok(Report::new(
        json!({
            "source": resolution.source.as_str(),
            "name": resolution.name.as_ref().map(KeyName::as_str),
            "tail": resolution.secret.as_ref().map(Secret::tail),
        }),
        human,
    ))
}

fn import_env(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &["--name"], &["--remove-env", "--no-check"])?;
    no_positional(&parsed)?;
    let name = key_name(parsed.value("--name").unwrap_or(IMPORTED_NAME))?;
    let legacy = cx.legacy.read().ok_or_else(|| Failure {
        exit: Exit::NotFound,
        code: "not-found",
        message: t().cli_no_legacy_key.to_owned(),
    })?;
    // Clean and validate the hand-typed variable like every other entry path.
    let secret = Secret::from_input(legacy.expose())
        .ok_or_else(|| Failure::error("invalid-input", t().key_input_invalid))?;
    drop(legacy);
    let manager = cx.manager();
    let probe = (!parsed.switch("--no-check")).then(|| manager.probe(&secret));
    if probe == Some(Probe::Rejected) {
        return Err(Failure::rejected());
    }
    let made_default = manager
        .import(secret, name.clone(), probe)
        .map_err(Failure::key)?;
    let removed = parsed.switch("--remove-env");
    if removed {
        cx.legacy.remove().map_err(Failure::io)?;
    }
    let text = t();
    let mut report = Report::new(
        json!({ "name": name.as_str(), "default": made_default, "removedEnv": removed }),
        fill(text.cli_imported, &[("name", name.as_str())]),
    );
    if made_default {
        report = report.warn(text.cli_imported_default);
    }
    if removed {
        report = report.warn(text.cli_env_removed);
    }
    if probe == Some(Probe::Unreachable) {
        report = report.warn(fill(text.cli_saved_unchecked, &[("name", name.as_str())]));
    }
    Ok(report)
}
```

- [ ] **Step 4: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml`
Expected: 全部 PASS（`cli::keys` 17 個）。

- [ ] **Step 5: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先 fmt）。

```powershell
git add tray/src/text.rs tray/src/cli/keys.rs
git commit -m "Add the remaining gputw-mcp-cli key commands" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 19: 「GPUtw MCP 管理」視窗與金鑰分頁

單一實例的原生視窗：分頁列（目前只有「金鑰」，第 3 期加入「Skill」）、說明與〈如何取得金鑰〉連結、暫存資料夾紅色橫幅、`HKCU\Environment` 橫幅、沒有金鑰時的三步驟引導、金鑰清單、按鈕列、每 2 秒更新的「使用中的連線」清單（GLOSSARY 的**連線狀態**指單一連線「啟動中／就緒」的圖示顏色，這份清單不顯示它，所以不用這個詞）。開啟時在背景檢查全部金鑰（每支每天最多一次）。本任務先接上「設為預設」與「檢查狀態」，其餘按鈕在 Task 20 接上。

**Files:**
- Modify: `tray/src/text.rs`, `tray/src/gui/mod.rs`, `tray/src/main.rs`, `tray/src/tray.rs`（刪除 `show_usage`）
- Create: `tray/src/gui/list.rs`, `tray/src/gui/manager.rs`

**Interfaces:**
- Consumes: `Controls`、`Rect`、`register_class`、`busy`、`init`、`KeyManager`、`KeyEntry`、`DAILY_PROBE_AGE`、`CredentialVault`、`DataDir`、`GpuTwProber`、`Probe`、`SystemClock`、`UserEnvironment`、`connections::{list, count_for}`、`clock::{format_local, filetime_to_unix}`、`mcp_config::in_temporary_folder`、`launch::open_url`、`win::{message_box, shared, wide, Handle}`、`instance::suffix`、`vault::is_unavailable`。
- Produces:
  - `gputw_mcp::gui::Services { pub vault: CredentialVault, pub dir: DataDir }`：`open() -> io::Result<Services>`、`manager(&self) -> KeyManager<'_>`。
  - `gputw_mcp::gui::list::{add_tab(tab: HWND, index: usize, label: &str), add_columns(list: HWND, ui: &Controls, columns: &[(&str, i32)]), set_rows(list: HWND, rows: &[Vec<String>]), set_cell(list: HWND, row: usize, column: i32, text: &str), selected(list: HWND) -> Option<usize>, select(list: HWND, row: usize)}`。
  - `gputw_mcp::gui::manager::run() -> u8`、`manager::KEY_HELP_URL`。視窗類別 `GPUtwMcpManager{suffix}`、單一實例 mutex `Local\GPUtwMcp.Manager{suffix}`。
  - 控制項 id（Task 20 使用）：`ADD = 20`、`ROTATE = 21`、`RENAME = 22`、`SET_DEFAULT = 23`、`REMOVE = 24`、`CHECK = 25`、`CONNECT = 26`、`IMPORT = 15`；`Manager` 方法 `selected_key(&self) -> Option<KeyName>`、`reload(&mut self, select: Option<&KeyName>)`、`info(&self, message: &str)`、`error(&self, message: &str)`。
  - `gputw-mcp.exe` 無參數與 `--keys` 開啟管理視窗。
  - 新字串：`manager_title`、`tab_keys`、`keys_intro`、`keys_help_link`、`banner_temp`、`banner_legacy`、`button_import`、`onboarding`、`column_name`、`column_default`、`column_expiry`、`column_status`、`column_tail`、`column_in_use`、`button_add`、`button_rotate`、`button_rename`、`button_set_default`、`button_remove`、`button_check`、`button_connect`、`connections_label`、`column_client`、`column_key`、`column_source`、`column_started`、`check_done`。

- [ ] **Step 1: 字串與共用服務**

在 `tray/src/text.rs` 的 `texts!` 最後加入：

```rust
    manager_title: "GPUtw MCP 管理", "GPUtw MCP Manager";
    tab_keys: "金鑰", "Keys";
    keys_intro: "金鑰只存放在這台電腦的 Windows 認證管理員。MCP 用戶端用 --key <名稱> 選擇具名金鑰；沒有指定時使用預設金鑰。", "Keys are stored only in Windows Credential Manager on this computer. MCP clients pick a named key with --key <name>, or use the default key.";
    keys_help_link: "<a>如何取得金鑰</a>", "<a>How to get an API key</a>";
    banner_temp: "這個程式位在暫存資料夾。請先把整個 GPUtw-MCP 資料夾解壓縮到固定位置；在那之前無法複製登錄指令。", "This program is running from a temporary folder. Extract the whole GPUtw-MCP folder to a permanent location first; copying registration commands is disabled until then.";
    banner_legacy: "偵測到使用者環境變數 GPUTW_API_KEY。它以明文存放，並會傳給你開啟的每個程式，建議匯入為具名金鑰。", "The GPUTW_API_KEY user environment variable is set. It is stored as plain text and passed to every program you start, so import it as a named key.";
    button_import: "匯入為具名金鑰…", "Import as named key…";
    onboarding: "開始使用：\n1. 新增金鑰：按「新增金鑰…」，貼上在 GPUtw 建立的金鑰。\n2. 連接到 AI 工具：按「連接到 AI 工具…」，把登錄指令貼到 PowerShell 執行。\n3. 在 AI 工具中試用：重新開啟 AI 工具，請它列出你的 GPUtw 執行個體。", "Getting started:\n1. Add a key: click Add key… and paste a key you created on GPUtw.\n2. Connect to an AI tool: click Connect to AI tool… and run the registration command in PowerShell.\n3. Try it: reopen the AI tool and ask it to list your GPUtw instances.";
    column_name: "名稱", "Name";
    column_default: "預設", "Default";
    column_expiry: "到期日", "Expiry date";
    column_status: "狀態", "Status";
    column_tail: "金鑰結尾", "Key ending";
    column_in_use: "使用中", "In use";
    button_add: "新增金鑰…", "Add key…";
    button_rotate: "更換金鑰…", "Replace key…";
    button_rename: "重新命名…", "Rename…";
    button_set_default: "設為預設", "Set as default";
    button_remove: "移除…", "Remove…";
    button_check: "檢查狀態", "Check status";
    button_connect: "連接到 AI 工具…", "Connect to AI tool…";
    connections_label: "使用中的連線", "Active connections";
    column_client: "用戶端", "Client";
    column_key: "金鑰", "Key";
    column_source: "來源", "Source";
    column_started: "開始時間", "Started";
    check_done: "金鑰「{name}」：{status}", "Key “{name}”: {status}";
```

在 `tray/src/gui/mod.rs` 的模組宣告改成：

```rust
pub mod dialogs;
pub mod form;
pub mod list;
pub mod manager;
```

並加入 import 與 `Services`：

```rust
use crate::clock::SystemClock;
use crate::data::DataDir;
use crate::keys::manager::KeyManager;
use crate::keys::probe::GpuTwProber;
use crate::keys::vault::CredentialVault;
use std::io;

/// The real Credential Manager and data folder for this test group.
pub struct Services {
    pub vault: CredentialVault,
    pub dir: DataDir,
}

impl Services {
    pub fn open() -> io::Result<Self> {
        Ok(Self {
            vault: CredentialVault::current()?,
            dir: DataDir::user()?,
        })
    }

    pub fn manager(&self) -> KeyManager<'_> {
        KeyManager {
            vault: &self.vault,
            prober: &GpuTwProber,
            clock: &SystemClock,
            dir: &self.dir,
        }
    }
}
```

- [ ] **Step 2: ListView 與分頁工具**

建立 `tray/src/gui/list.rs`：

```rust
//! ListView and tab control helpers.

use crate::gui::form::Controls;
use crate::win::wide;
use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::UI::Controls::{
    LVCF_TEXT, LVCF_WIDTH, LVCOLUMNW, LVIF_TEXT, LVIS_FOCUSED, LVIS_SELECTED, LVITEMW,
    LVM_DELETEALLITEMS, LVM_GETNEXTITEM, LVM_INSERTCOLUMNW, LVM_INSERTITEMW,
    LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_SETITEMSTATE, LVM_SETITEMTEXTW, LVNI_SELECTED,
    LVS_EX_FULLROWSELECT, TCIF_TEXT, TCITEMW, TCM_INSERTITEMW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SendMessageW;

pub fn add_tab(tab: HWND, index: usize, label: &str) {
    let mut text = wide(label);
    let item = TCITEMW {
        mask: TCIF_TEXT,
        pszText: text.as_mut_ptr(),
        ..Default::default()
    };
    unsafe { SendMessageW(tab, TCM_INSERTITEMW, index, (&raw const item) as LPARAM) };
}

/// Column widths are at 96 DPI.
pub fn add_columns(list: HWND, ui: &Controls, columns: &[(&str, i32)]) {
    unsafe {
        SendMessageW(
            list,
            LVM_SETEXTENDEDLISTVIEWSTYLE,
            LVS_EX_FULLROWSELECT as usize,
            LVS_EX_FULLROWSELECT as LPARAM,
        )
    };
    for (index, (title, width)) in columns.iter().enumerate() {
        let mut text = wide(title);
        let column = LVCOLUMNW {
            mask: LVCF_TEXT | LVCF_WIDTH,
            cx: ui.px(*width),
            pszText: text.as_mut_ptr(),
            ..Default::default()
        };
        unsafe { SendMessageW(list, LVM_INSERTCOLUMNW, index, (&raw const column) as LPARAM) };
    }
}

pub fn set_rows(list: HWND, rows: &[Vec<String>]) {
    unsafe { SendMessageW(list, LVM_DELETEALLITEMS, 0, 0) };
    for (row, cells) in rows.iter().enumerate() {
        for (column, cell) in cells.iter().enumerate() {
            let message = if column == 0 {
                LVM_INSERTITEMW
            } else {
                LVM_SETITEMTEXTW
            };
            write_cell(list, message, row, column as i32, cell);
        }
    }
}

pub fn set_cell(list: HWND, row: usize, column: i32, text: &str) {
    write_cell(list, LVM_SETITEMTEXTW, row, column, text);
}

fn write_cell(list: HWND, message: u32, row: usize, column: i32, text: &str) {
    let mut text = wide(text);
    let item = LVITEMW {
        mask: LVIF_TEXT,
        iItem: row as i32,
        iSubItem: column,
        pszText: text.as_mut_ptr(),
        ..Default::default()
    };
    unsafe { SendMessageW(list, message, row, (&raw const item) as LPARAM) };
}

pub fn selected(list: HWND) -> Option<usize> {
    let index = unsafe { SendMessageW(list, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as LPARAM) };
    usize::try_from(index).ok()
}

pub fn select(list: HWND, row: usize) {
    let state = LVIS_SELECTED | LVIS_FOCUSED;
    let item = LVITEMW {
        stateMask: state,
        state,
        ..Default::default()
    };
    unsafe { SendMessageW(list, LVM_SETITEMSTATE, row, (&raw const item) as LPARAM) };
}
```

- [ ] **Step 3: 管理視窗**

建立 `tray/src/gui/manager.rs`：

```rust
//! "GPUtw MCP 管理": one window per test group, with the Keys tab.

use crate::clock::{filetime_to_unix, format_local, Clock, SystemClock};
use crate::connections::{self, Connection};
use crate::gui::form::{Controls, Rect};
use crate::gui::{self, list, Services};
use crate::instance;
use crate::keys::legacy::{LegacyEnv, UserEnvironment};
use crate::keys::manager::{KeyEntry, DAILY_PROBE_AGE};
use crate::keys::name::KeyName;
use crate::keys::probe::{GpuTwProber, Probe, Prober};
use crate::keys::vault;
use crate::launch;
use crate::mcp_config;
use crate::text::{fill, t};
use crate::win::{message_box, shared, wide, window_is_ours, Handle};
use std::cell::RefCell;
use std::env;
use std::io;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::thread;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::{
    GetSysColorBrush, SetBkMode, SetTextColor, COLOR_BTNFACE, HDC, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Controls::{
    LVN_ITEMCHANGED, LVS_NOSORTHEADER, LVS_REPORT, LVS_SHOWSELALWAYS, LVS_SINGLESEL, NMHDR,
    NM_CLICK, NM_RETURN, WC_LINK, WC_LISTVIEWW, WC_TABCONTROLW,
};
use windows_sys::Win32::UI::HiDpi::AdjustWindowRectExForDpi;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// GPUtw's documentation for AI assistants, which explains how to create a key.
pub const KEY_HELP_URL: &str = "https://gputw.ai/zh-TW/docs/ai-assistant";
const CLASS: &str = "GPUtwMcpManager";

const TAB: i32 = 10;
const INTRO: i32 = 11;
const HELP_LINK: i32 = 12;
const TEMP_BANNER: i32 = 13;
const LEGACY_BANNER: i32 = 14;
pub(crate) const IMPORT: i32 = 15;
const ONBOARDING: i32 = 16;
const KEY_LIST: i32 = 17;
pub(crate) const ADD: i32 = 20;
pub(crate) const ROTATE: i32 = 21;
pub(crate) const RENAME: i32 = 22;
pub(crate) const SET_DEFAULT: i32 = 23;
pub(crate) const REMOVE: i32 = 24;
pub(crate) const CHECK: i32 = 25;
pub(crate) const CONNECT: i32 = 26;
const CONNECTIONS_LABEL: i32 = 30;
const CONNECTION_LIST: i32 = 31;
const ACTIONS: [i32; 7] = [ADD, ROTATE, RENAME, SET_DEFAULT, REMOVE, CHECK, CONNECT];
const ALL_CONTROLS: [i32; 17] = [
    TAB,
    INTRO,
    HELP_LINK,
    TEMP_BANNER,
    LEGACY_BANNER,
    IMPORT,
    ONBOARDING,
    KEY_LIST,
    ADD,
    ROTATE,
    RENAME,
    SET_DEFAULT,
    REMOVE,
    CHECK,
    CONNECT,
    CONNECTIONS_LABEL,
    CONNECTION_LIST,
];
const IN_USE_COLUMN: i32 = 5;
const REFRESH_TIMER: usize = 1;
const REFRESH_MS: u32 = 2_000;
const CHECKED: u32 = WM_APP + 10;
const WIDTH: i32 = 720;
const HIDDEN: Rect = (0, 0, 0, 0);
/// COLORREF is 0x00BBGGRR.
const BANNER_RED: u32 = 0x0000_00C0;

pub fn run() -> u8 {
    gui::init();
    let suffix = match instance::suffix() {
        Ok(suffix) => suffix,
        Err(error) => return fail(&error.to_string()),
    };
    let class_name = format!("{CLASS}{suffix}");
    let _single = match single_instance(&suffix) {
        Ok(Some(handle)) => handle,
        Ok(None) => {
            activate(&class_name);
            return 0;
        }
        Err(error) => return fail(&error.to_string()),
    };
    let services = match Services::open() {
        Ok(services) => services,
        Err(error) => return fail(&error_text(&error)),
    };
    let class = wide(&class_name);
    if !gui::register_class(&class, manager_proc) {
        return fail(&io::Error::last_os_error().to_string());
    }
    let shell = Shell {
        pending: RefCell::new(Some(services)),
        state: RefCell::new(None),
    };
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    let title = wide(t().manager_title);
    let window = unsafe {
        CreateWindowExW(
            WS_EX_CONTROLPARENT,
            class.as_ptr(),
            title.as_ptr(),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            800,
            600,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            (&raw const shell).cast(),
        )
    };
    if window.is_null() {
        return fail(&io::Error::last_os_error().to_string());
    }
    unsafe {
        ShowWindow(window, SW_SHOWNORMAL);
        SetForegroundWindow(window);
    }
    let mut message = MSG::default();
    unsafe {
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            if IsDialogMessageW(window, &message) == 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
    0
}

fn fail(message: &str) -> u8 {
    message_box(null_mut(), t().manager_title, message, MB_ICONERROR);
    1
}

fn error_text(error: &io::Error) -> String {
    if vault::is_unavailable(error) {
        t().vault_unavailable.to_owned()
    } else {
        error.to_string()
    }
}

/// `None` when another manager window of this group is already open.
fn single_instance(suffix: &str) -> io::Result<Option<Handle>> {
    let name = wide(&format!("Local\\GPUtwMcp.Manager{suffix}"));
    let raw = unsafe { CreateMutexW(null(), 0, name.as_ptr()) };
    let existed = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    let handle = shared(Handle::new(raw)?)?;
    Ok((!existed).then_some(handle))
}

fn activate(class_name: &str) {
    let class = wide(class_name);
    unsafe {
        let window = FindWindowW(class.as_ptr(), null());
        if window.is_null() || !window_is_ours(window) {
            return;
        }
        if IsIconic(window) != 0 {
            ShowWindow(window, SW_RESTORE);
        }
        SetForegroundWindow(window);
    }
}

fn start_daily_check(window: HWND) {
    let target = window as usize;
    let _ = thread::Builder::new()
        .name("GPUtw key check".into())
        .spawn(move || {
            if let Ok(services) = Services::open() {
                let _ = services.manager().check_all(Some(DAILY_PROBE_AGE));
            }
            unsafe { PostMessageW(target as HWND, CHECKED, 0, 0) };
        });
}

fn banner_color(wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
    if unsafe { GetDlgCtrlID(lparam as HWND) } != TEMP_BANNER {
        return None;
    }
    let context = wparam as HDC;
    unsafe {
        SetTextColor(context, BANNER_RED);
        SetBkMode(context, TRANSPARENT as i32);
        Some(GetSysColorBrush(COLOR_BTNFACE) as LRESULT)
    }
}

struct Shell {
    pending: RefCell<Option<Services>>,
    state: RefCell<Option<Manager>>,
}

pub(crate) struct Manager {
    pub(crate) services: Services,
    pub(crate) ui: Controls,
    pub(crate) keys: Vec<KeyEntry>,
    connections: Vec<Connection>,
    legacy: bool,
    pub(crate) in_temp: bool,
    // Read by `connect` in Task 20, which removes this attribute.
    #[allow(dead_code)]
    pub(crate) launcher: PathBuf,
}

impl Manager {
    fn create(window: HWND, services: Services) -> Self {
        let launcher = env::current_exe().unwrap_or_default();
        let mut manager = Self {
            services,
            ui: Controls::new(window),
            keys: Vec::new(),
            connections: Vec::new(),
            legacy: false,
            in_temp: mcp_config::in_temporary_folder(&launcher),
            launcher,
        };
        manager.build();
        manager.reload(None);
        unsafe { SetTimer(window, REFRESH_TIMER, REFRESH_MS, None) };
        start_daily_check(window);
        manager
    }

    fn build(&self) {
        let ui = &self.ui;
        let text = t();
        let tab = ui.add(WC_TABCONTROLW, "", WS_CLIPSIBLINGS, 0, TAB, HIDDEN);
        list::add_tab(tab, 0, text.tab_keys);
        ui.label(INTRO, text.keys_intro, HIDDEN);
        ui.add(WC_LINK, text.keys_help_link, WS_TABSTOP, 0, HELP_LINK, HIDDEN);
        ui.label(TEMP_BANNER, text.banner_temp, HIDDEN);
        ui.label(LEGACY_BANNER, text.banner_legacy, HIDDEN);
        ui.button(IMPORT, text.button_import, HIDDEN, false);
        ui.label(ONBOARDING, text.onboarding, HIDDEN);
        let keys = ui.add(
            WC_LISTVIEWW,
            "",
            WS_TABSTOP | LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | LVS_NOSORTHEADER,
            WS_EX_CLIENTEDGE,
            KEY_LIST,
            HIDDEN,
        );
        list::add_columns(
            keys,
            ui,
            &[
                (text.column_name, 130),
                (text.column_default, 60),
                (text.column_expiry, 100),
                (text.column_status, 150),
                (text.column_tail, 90),
                (text.column_in_use, 70),
            ],
        );
        let labels = [
            text.button_add,
            text.button_rotate,
            text.button_rename,
            text.button_set_default,
            text.button_remove,
            text.button_check,
            text.button_connect,
        ];
        for (id, label) in ACTIONS.into_iter().zip(labels) {
            ui.button(id, label, HIDDEN, false);
        }
        ui.label(CONNECTIONS_LABEL, text.connections_label, HIDDEN);
        let connections = ui.add(
            WC_LISTVIEWW,
            "",
            WS_TABSTOP | LVS_REPORT | LVS_NOSORTHEADER,
            WS_EX_CLIENTEDGE,
            CONNECTION_LIST,
            HIDDEN,
        );
        list::add_columns(
            connections,
            ui,
            &[
                (text.column_client, 200),
                (text.column_key, 140),
                (text.column_source, 170),
                (text.column_started, 150),
            ],
        );
    }

    /// Places every control from the top down, skipping hidden banners.
    fn layout(&self) {
        let ui = &self.ui;
        let inner = WIDTH - 32;
        ui.place(TAB, (12, 8, WIDTH - 24, 28));
        let mut y = 44;
        ui.place(INTRO, (16, y, inner, 36));
        y += 38;
        ui.place(HELP_LINK, (16, y, inner, 18));
        y += 26;
        ui.show(TEMP_BANNER, self.in_temp);
        if self.in_temp {
            ui.place(TEMP_BANNER, (16, y, inner, 36));
            y += 42;
        }
        ui.show(LEGACY_BANNER, self.legacy);
        ui.show(IMPORT, self.legacy);
        if self.legacy {
            ui.place(LEGACY_BANNER, (16, y, inner - 166, 36));
            ui.place(IMPORT, (WIDTH - 16 - 156, y + 4, 156, 28));
            y += 42;
        }
        let empty = self.keys.is_empty();
        ui.show(ONBOARDING, empty);
        if empty {
            ui.place(ONBOARDING, (16, y, inner, 72));
            y += 78;
        }
        ui.place(KEY_LIST, (16, y, inner, 150));
        y += 158;
        for (index, id) in ACTIONS.into_iter().enumerate() {
            ui.place(id, (16 + index as i32 * 98, y, 93, 28));
        }
        y += 38;
        ui.place(CONNECTIONS_LABEL, (16, y, inner, 18));
        y += 22;
        ui.place(CONNECTION_LIST, (16, y, inner, 120));
        y += 132;
        self.resize_client(y);
    }

    fn resize_client(&self, height: i32) {
        let window = self.ui.window;
        let style = unsafe { GetWindowLongW(window, GWL_STYLE) } as u32;
        let ex_style = unsafe { GetWindowLongW(window, GWL_EXSTYLE) } as u32;
        let mut frame = RECT {
            left: 0,
            top: 0,
            right: self.ui.px(WIDTH),
            bottom: self.ui.px(height),
        };
        unsafe {
            AdjustWindowRectExForDpi(&mut frame, style, 0, ex_style, self.ui.dpi());
            SetWindowPos(
                window,
                null_mut(),
                0,
                0,
                frame.right - frame.left,
                frame.bottom - frame.top,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    fn handle(&mut self, message: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
        match message {
            WM_COMMAND => {
                if ((wparam >> 16) & 0xffff) as u32 == BN_CLICKED {
                    self.command((wparam & 0xffff) as i32);
                }
                Some(0)
            }
            WM_NOTIFY => {
                let header = unsafe { &*(lparam as *const NMHDR) };
                self.notify(header);
                Some(0)
            }
            WM_TIMER if wparam == REFRESH_TIMER => {
                self.refresh_connections();
                Some(0)
            }
            CHECKED => {
                self.reload(None);
                Some(0)
            }
            WM_DPICHANGED => {
                let suggested = unsafe { *(lparam as *const RECT) };
                self.rescale((wparam & 0xffff) as u32, suggested);
                Some(0)
            }
            _ => None,
        }
    }

    fn command(&mut self, id: i32) {
        match id {
            SET_DEFAULT => self.set_default(),
            CHECK => self.check(),
            _ => {}
        }
    }

    fn notify(&mut self, header: &NMHDR) {
        let id = header.idFrom as i32;
        if id == HELP_LINK && matches!(header.code, NM_CLICK | NM_RETURN) {
            launch::open_url(KEY_HELP_URL);
        }
        if id == KEY_LIST && header.code == LVN_ITEMCHANGED {
            self.update_buttons();
        }
    }

    fn rescale(&mut self, dpi: u32, suggested: RECT) {
        self.ui.set_dpi(dpi);
        for id in ALL_CONTROLS {
            self.ui.refont(id);
        }
        unsafe {
            SetWindowPos(
                self.ui.window,
                null_mut(),
                suggested.left,
                suggested.top,
                suggested.right - suggested.left,
                suggested.bottom - suggested.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )
        };
        self.layout();
    }

    pub(crate) fn info(&self, message: &str) {
        message_box(self.ui.window, t().manager_title, message, MB_ICONINFORMATION);
    }

    pub(crate) fn error(&self, message: &str) {
        message_box(self.ui.window, t().manager_title, message, MB_ICONWARNING);
    }

    pub(crate) fn selected_key(&self) -> Option<KeyName> {
        list::selected(self.ui.item(KEY_LIST))
            .and_then(|row| self.keys.get(row))
            .map(|entry| entry.name.clone())
    }

    /// Reloads keys, banners and connections, then selects `select` or the previous row.
    pub(crate) fn reload(&mut self, select: Option<&KeyName>) {
        let selected = select.cloned().or_else(|| self.selected_key());
        match self.services.manager().list() {
            Ok(keys) => self.keys = keys,
            Err(error) => {
                self.keys.clear();
                self.error(&error_text(&error));
            }
        }
        self.legacy = UserEnvironment.read().is_some();
        self.connections = connections::list().unwrap_or_default();
        self.fill_keys();
        if let Some(row) = selected.and_then(|name| self.keys.iter().position(|entry| entry.name == name)) {
            list::select(self.ui.item(KEY_LIST), row);
        }
        self.fill_connections();
        self.layout();
        self.update_buttons();
    }

    fn fill_keys(&self) {
        let text = t();
        let rows: Vec<Vec<String>> = self
            .keys
            .iter()
            .map(|entry| {
                vec![
                    entry.name.to_string(),
                    if entry.is_default { "✓".to_owned() } else { String::new() },
                    entry
                        .expires
                        .map_or_else(|| text.never_expires.to_owned(), |date| date.to_string()),
                    entry.state.label(text),
                    format!("…{}", entry.tail),
                    connections::count_for(&self.connections, &entry.name).to_string(),
                ]
            })
            .collect();
        list::set_rows(self.ui.item(KEY_LIST), &rows);
    }

    fn fill_connections(&self) {
        let text = t();
        let offset = SystemClock.utc_offset();
        let rows: Vec<Vec<String>> = self
            .connections
            .iter()
            .map(|connection| {
                vec![
                    if connection.client.is_empty() {
                        text.unknown_client_name.to_owned()
                    } else {
                        connection.client.clone()
                    },
                    connection.key.as_ref().map(ToString::to_string).unwrap_or_default(),
                    connection.source.label(text).to_owned(),
                    format_local(filetime_to_unix(connection.created), offset),
                ]
            })
            .collect();
        list::set_rows(self.ui.item(CONNECTION_LIST), &rows);
    }

    fn refresh_connections(&mut self) {
        let connections = connections::list().unwrap_or_default();
        if connections == self.connections {
            return;
        }
        self.connections = connections;
        self.fill_connections();
        let keys = self.ui.item(KEY_LIST);
        for (row, entry) in self.keys.iter().enumerate() {
            let count = connections::count_for(&self.connections, &entry.name);
            list::set_cell(keys, row, IN_USE_COLUMN, &count.to_string());
        }
    }

    fn update_buttons(&self) {
        let selected = self.selected_key().is_some();
        for id in [ROTATE, RENAME, SET_DEFAULT, REMOVE, CHECK] {
            self.ui.enable(id, selected);
        }
    }

    fn set_default(&mut self) {
        let Some(name) = self.selected_key() else {
            return;
        };
        if let Err(error) = self.services.manager().set_default(Some(&name)) {
            self.error(&error.to_string());
        }
        self.reload(Some(&name));
    }

    fn check(&mut self) {
        let Some(name) = self.selected_key() else {
            return;
        };
        let text = t();
        let manager = self.services.manager();
        let secret = match manager.read_secret(&name) {
            Ok(secret) => secret,
            Err(error) => {
                self.error(&error.to_string());
                return;
            }
        };
        let probe = gui::busy(self.ui.window, || GpuTwProber.probe(&secret));
        drop(secret);
        let status = match manager.record_probe(&name, probe) {
            Ok(_) if probe == Probe::Unreachable => text.probe_unreachable.to_owned(),
            Ok(state) => state.label(text),
            Err(error) => error.to_string(),
        };
        self.info(&fill(
            text.check_done,
            &[("name", name.as_str()), ("status", &status)],
        ));
        self.reload(Some(&name));
    }
}

unsafe extern "system" fn manager_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        let create = unsafe { &*(lparam as *const CREATESTRUCTW) };
        unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, create.lpCreateParams as isize) };
    }
    let pointer = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as *const Shell;
    let Some(shell) = (unsafe { pointer.as_ref() }) else {
        return unsafe { DefWindowProcW(window, message, wparam, lparam) };
    };
    match message {
        WM_CREATE => {
            let services = shell.pending.borrow_mut().take();
            if let Some(services) = services {
                let manager = Manager::create(window, services);
                *shell.state.borrow_mut() = Some(manager);
            }
            0
        }
        WM_CTLCOLORSTATIC => banner_color(wparam, lparam)
            .unwrap_or_else(|| unsafe { DefWindowProcW(window, message, wparam, lparam) }),
        WM_DESTROY => {
            unsafe {
                KillTimer(window, REFRESH_TIMER);
                PostQuitMessage(0);
            }
            0
        }
        WM_NCDESTROY => {
            unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, 0) };
            unsafe { DefWindowProcW(window, message, wparam, lparam) }
        }
        _ => {
            // A handler that shows a dialog keeps the state borrowed; nested messages fall
            // through to the default procedure.
            let handled = shell.state.try_borrow_mut().ok().and_then(|mut state| {
                state
                    .as_mut()
                    .and_then(|manager| manager.handle(message, wparam, lparam))
            });
            handled.unwrap_or_else(|| unsafe { DefWindowProcW(window, message, wparam, lparam) })
        }
    }
}
```

在 `tray/src/tray.rs` 刪除整個 `pub fn show_usage`。

把 `tray/src/main.rs` 的 import 改成：

```rust
use gputw_mcp::keys::name::KeyName;
use gputw_mcp::text::t;
use gputw_mcp::{args, gui, session, updates, win};
```

並把 `None => { tray::show_usage(); ExitCode::SUCCESS }` 換成：

```rust
        None | Some("--keys") => ExitCode::from(gui::manager::run()),
```

- [ ] **Step 4: 建置與手動確認**

```powershell
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml
cargo +1.91.0 build --locked --manifest-path tray/Cargo.toml
$env:GPUTW_MCP_INSTANCE = 'manual-ui'
Start-Process tray/target/debug/gputw-mcp.exe
Start-Process tray/target/debug/gputw-mcp.exe -ArgumentList '--keys'
'gputw_live_manual_0001' | & tray/target/debug/gputw-mcp-cli.exe key add sample --stdin --no-check --default
```

Expected：
1. 第一次啟動開出「GPUtw MCP 管理」視窗，只有一個「金鑰」分頁；沒有金鑰時顯示三步驟引導。
2. 第二次啟動（`--keys`）不開新視窗，而是把原視窗帶到前景。
3. 金鑰清單只在按鈕動作或背景檢查完成後重新載入。用 CLI 新增 `sample` 後關閉並重新開啟視窗，清單出現 `sample`，預設欄為 ✓，金鑰結尾為 `…0001`。
4. 選取 `sample` 後「設為預設」「檢查狀態」可按；按「檢查狀態」會出現忙碌游標，然後顯示「金鑰「sample」：金鑰無效」（假金鑰）或「無法連線 GPUtw」。
5. 點〈如何取得金鑰〉開啟瀏覽器。
6. 把視窗拖到不同縮放比例的螢幕，字型與版面跟著縮放。
7. 若使用者環境變數有 `GPUTW_API_KEY`，顯示橫幅與「匯入為具名金鑰…」按鈕（Task 20 接上動作）。

清理：

```powershell
& tray/target/debug/gputw-mcp-cli.exe key remove sample --yes
Remove-Item Env:GPUTW_MCP_INSTANCE
Remove-Item -Recurse -Force (Join-Path $env:LOCALAPPDATA 'GPUtw-MCP\manual-ui') -ErrorAction SilentlyContinue
```

- [ ] **Step 5: 檢查並 commit**

Run：三個 Global Constraints 檢查指令。

```powershell
git add tray/src/text.rs tray/src/gui/mod.rs tray/src/gui/list.rs tray/src/gui/manager.rs tray/src/main.rs tray/src/tray.rs
git commit -m "Open the GPUtw MCP manager window with the Keys tab" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 20: 金鑰分頁的對話框與動作

新增／更換金鑰、重新命名、移除（含改選預設金鑰）、連接到 AI 工具、匯入 `GPUTW_API_KEY`。

**Files:**
- Modify: `tray/src/text.rs`, `tray/src/gui/mod.rs`, `tray/src/gui/manager.rs`
- Create: `tray/src/gui/key_dialog.rs`, `tray/src/gui/connect_dialog.rs`

**Interfaces:**
- Consumes: `Form`、`run_modal`、`Controls`、`dialogs::{ask, prompt_text, choose, ok_cancel, summary_text}`、`busy`、`copy_text`、`clear_clipboard`、`GpuTwProber`、`Probe`、`NewKey`、`KeyManager::{save_key, rename, remove, set_default, import}`、`UserEnvironment`、`mcp_config::{codex_command, json_config}`、Task 19 的 `Manager` 與控制項 id。
- Produces:
  - `gputw_mcp::gui::key_dialog::KeyDialogMode { Add { existing: Vec<KeyName> }, Rotate(KeyName) }`、`key_dialog::KeyDialogResult { pub key: NewKey, pub probe: Option<Probe>, pub clear_clipboard: bool }`、`key_dialog::show(owner: HWND, mode: KeyDialogMode, make_default: bool) -> Option<KeyDialogResult>`（按「儲存」時先探測；401 時詢問 [返回修改]（預設）或 [仍要儲存]；無法連線時 `probe` 為 `None`，存成「未檢查」）。
  - `gputw_mcp::gui::connect_dialog::show(owner: HWND, keys: &[KeyName], initial: Option<&KeyName>, launcher: &Path, in_temp: bool)`。
  - 新字串：`add_title`、`rotate_title`、`field_name`、`field_key`、`field_expiry`、`expiry_hint`、`make_default`、`clear_clipboard`、`rejected_title`、`rejected_question`、`button_back`、`button_save_anyway`、`saved_unchecked`、`rename_title`、`rename_label`、`renamed_notice`、`remove_title`、`remove_question`、`button_remove_confirm`、`choose_default_title`、`choose_default_label`、`no_default_choice`、`import_title`、`import_name_label`、`import_delete_question`、`button_keep`、`button_delete`、`connect_title`、`connect_key_label`、`connect_default_key`、`connect_client_label`、`connect_command_label`、`button_copy`、`copied`、`button_close`、`client_codex`、`client_json`。

- [ ] **Step 1: 字串**

在 `tray/src/text.rs` 的 `texts!` 最後加入：

```rust
    add_title: "新增金鑰", "Add key";
    rotate_title: "更換金鑰「{name}」", "Replace key “{name}”";
    field_name: "名稱", "Name";
    field_key: "金鑰", "API key";
    field_expiry: "到期日", "Expiry date";
    expiry_hint: "取消勾選日期表示不會到期。", "Clear the date check box if the key never expires.";
    make_default: "設為預設金鑰", "Use as the default key";
    clear_clipboard: "儲存後清除剪貼簿", "Clear the clipboard after saving";
    rejected_title: "金鑰無效", "Key rejected";
    rejected_question: "GPUtw 拒絕了這支金鑰（HTTP 401）。可能貼錯、已過期或已被撤銷。", "GPUtw rejected this key (HTTP 401). It may be mistyped, expired or revoked.";
    button_back: "返回修改", "Go back";
    button_save_anyway: "仍要儲存", "Save anyway";
    saved_unchecked: "無法連線 GPUtw，金鑰已儲存，狀態為「未檢查」。", "Could not reach GPUtw. The key was saved as not checked.";
    rename_title: "重新命名金鑰", "Rename key";
    rename_label: "「{name}」的新名稱：", "New name for “{name}”:";
    renamed_notice: "已改名。用 --key {old} 登錄的 MCP 用戶端要改成 --key {new}，否則下次連線會被拒絕。", "Renamed. Change MCP clients registered with --key {old} to --key {new}; otherwise their next connection will be refused.";
    remove_title: "移除金鑰", "Remove key";
    remove_question: "要從這台電腦移除金鑰「{name}」嗎？\n只會從這台電腦刪除，GPUtw 上的金鑰仍然有效。", "Remove key “{name}” from this computer?\nThis only deletes it here; the key stays valid on GPUtw.";
    button_remove_confirm: "移除", "Remove";
    choose_default_title: "選擇預設金鑰", "Choose default key";
    choose_default_label: "移除的是預設金鑰。要改用哪支當預設金鑰？", "You removed the default key. Which key should be the default now?";
    no_default_choice: "不設定預設金鑰", "No default key";
    import_title: "匯入 GPUTW_API_KEY", "Import GPUTW_API_KEY";
    import_name_label: "具名金鑰的名稱：", "Name for the named key:";
    import_delete_question: "已匯入為「{name}」。要刪除使用者環境變數 GPUTW_API_KEY 嗎？刪除後它不會再以明文傳給其他程式。", "Imported as “{name}”. Delete the GPUTW_API_KEY user environment variable? It will no longer be passed to other programs as plain text.";
    button_keep: "保留", "Keep";
    button_delete: "刪除", "Delete";
    connect_title: "連接到 AI 工具", "Connect to AI tool";
    connect_key_label: "金鑰", "Key";
    connect_default_key: "預設金鑰（不加 --key）", "Default key (no --key)";
    connect_client_label: "AI 工具", "AI tool";
    connect_command_label: "登錄指令（不含金鑰本身）：", "Registration command (it does not contain the key):";
    button_copy: "複製", "Copy";
    copied: "已複製。", "Copied.";
    button_close: "關閉", "Close";
    client_codex: "Codex（PowerShell）", "Codex (PowerShell)";
    client_json: "JSON 設定", "JSON configuration";
```

在 `tray/src/gui/mod.rs` 的模組宣告加入 `pub mod connect_dialog;` 與 `pub mod key_dialog;`。

- [ ] **Step 2: 新增／更換金鑰對話框**

建立 `tray/src/gui/key_dialog.rs`：

```rust
//! Add or replace a key. The key field is masked and never shown back.

use crate::gui::busy;
use crate::gui::dialogs::{ask, ok_cancel, summary_text};
use crate::gui::form::{run_modal, Controls, Form};
use crate::keys::manager::NewKey;
use crate::keys::name::KeyName;
use crate::keys::probe::{GpuTwProber, Probe, Prober};
use crate::text::{fill, t};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{EN_CHANGE, ES_LOWERCASE, ES_PASSWORD, ES_READONLY};

const NAME_LABEL: i32 = 200;
const NAME: i32 = 201;
const SECRET_LABEL: i32 = 202;
const SECRET: i32 = 203;
const SUMMARY: i32 = 204;
const EXPIRY_LABEL: i32 = 205;
const EXPIRY: i32 = 206;
const EXPIRY_HINT: i32 = 207;
const MAKE_DEFAULT: i32 = 208;
const CLEAR_CLIPBOARD: i32 = 209;
const MESSAGE: i32 = 210;
const WIDTH: i32 = 460;

pub enum KeyDialogMode {
    Add { existing: Vec<KeyName> },
    Rotate(KeyName),
}

pub struct KeyDialogResult {
    pub key: NewKey,
    /// `None` when GPUtw could not be reached; the key is saved as not checked.
    pub probe: Option<Probe>,
    pub clear_clipboard: bool,
}

struct KeyDialog {
    mode: KeyDialogMode,
    make_default: bool,
    result: Option<KeyDialogResult>,
}

impl KeyDialog {
    fn refuse(&self, ui: &Controls, focus: i32, message: &str) -> bool {
        ui.set_text(MESSAGE, message);
        ui.focus(focus);
        false
    }
}

impl Form for KeyDialog {
    fn title(&self) -> String {
        match &self.mode {
            KeyDialogMode::Add { .. } => t().add_title.to_owned(),
            KeyDialogMode::Rotate(name) => fill(t().rotate_title, &[("name", name.as_str())]),
        }
    }

    fn size(&self) -> (i32, i32) {
        (WIDTH, 300)
    }

    fn create(&mut self, ui: &Controls) {
        let text = t();
        let (name, read_only) = match &self.mode {
            KeyDialogMode::Add { .. } => (String::new(), 0),
            KeyDialogMode::Rotate(name) => (name.to_string(), ES_READONLY as u32),
        };
        ui.label(NAME_LABEL, text.field_name, (16, 18, 100, 20));
        ui.edit(NAME, &name, (124, 16, 320, 24), ES_LOWERCASE as u32 | read_only);
        ui.label(SECRET_LABEL, text.field_key, (16, 52, 100, 20));
        ui.edit(SECRET, "", (124, 50, 320, 24), ES_PASSWORD as u32);
        ui.label(SUMMARY, "", (124, 78, 320, 18));
        ui.label(EXPIRY_LABEL, text.field_expiry, (16, 106, 100, 20));
        ui.date(EXPIRY, (124, 104, 180, 24));
        ui.set_date(EXPIRY, None);
        ui.label(EXPIRY_HINT, text.expiry_hint, (124, 132, 320, 18));
        ui.checkbox(MAKE_DEFAULT, text.make_default, (16, 160, 428, 22), self.make_default);
        // Replacing the default key keeps it the default (`save_key` never clears it), so
        // the box would offer a choice that does nothing.
        if matches!(self.mode, KeyDialogMode::Rotate(_)) && self.make_default {
            ui.enable(MAKE_DEFAULT, false);
        }
        ui.checkbox(CLEAR_CLIPBOARD, text.clear_clipboard, (16, 186, 428, 22), true);
        ui.label(MESSAGE, "", (16, 214, 428, 36));
        ok_cancel(ui, 256, WIDTH, text.button_save);
        ui.focus(match self.mode {
            KeyDialogMode::Add { .. } => NAME,
            KeyDialogMode::Rotate(_) => SECRET,
        });
    }

    fn command(&mut self, ui: &Controls, id: i32, code: u32) -> Option<bool> {
        if id == SECRET && code == EN_CHANGE {
            ui.set_text(SUMMARY, &summary_text(ui.secret(SECRET).as_ref()));
        }
        None
    }

    fn accept(&mut self, ui: &Controls) -> bool {
        let text = t();
        let name = match &self.mode {
            KeyDialogMode::Rotate(name) => name.clone(),
            KeyDialogMode::Add { existing } => match KeyName::parse(ui.text(NAME).trim()) {
                Some(name) if existing.contains(&name) => {
                    let message = fill(text.key_exists, &[("name", name.as_str())]);
                    return self.refuse(ui, NAME, &message);
                }
                Some(name) => name,
                None => return self.refuse(ui, NAME, text.invalid_key_name),
            },
        };
        let Some(secret) = ui.secret(SECRET) else {
            return self.refuse(ui, SECRET, text.key_input_invalid);
        };
        let probe = busy(ui.window, || GpuTwProber.probe(&secret));
        if probe == Probe::Rejected
            && ask(
                ui.window,
                text.rejected_title,
                text.rejected_question,
                &[text.button_back, text.button_save_anyway],
                0,
            ) != Some(1)
        {
            ui.focus(SECRET);
            return false;
        }
        ui.clear(SECRET);
        self.result = Some(KeyDialogResult {
            key: NewKey {
                name,
                secret,
                expires: ui.date_value(EXPIRY),
                make_default: ui.checked(MAKE_DEFAULT),
            },
            probe: (probe != Probe::Unreachable).then_some(probe),
            clear_clipboard: ui.checked(CLEAR_CLIPBOARD),
        });
        true
    }

    fn cancel(&mut self, ui: &Controls) {
        ui.clear(SECRET);
    }
}

/// `make_default` sets the initial state of the "default key" check box.
pub fn show(owner: HWND, mode: KeyDialogMode, make_default: bool) -> Option<KeyDialogResult> {
    let mut dialog = KeyDialog {
        mode,
        make_default,
        result: None,
    };
    run_modal(owner, &mut dialog);
    dialog.result
}
```

- [ ] **Step 3: 連接到 AI 工具對話框**

建立 `tray/src/gui/connect_dialog.rs`：

```rust
//! Shows a registration command for the chosen key and client. It never contains the key.

use crate::gui::copy_text;
use crate::gui::form::{run_modal, Controls, Form};
use crate::keys::name::KeyName;
use crate::mcp_config::{codex_command, json_config};
use crate::text::t;
use std::path::Path;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BN_CLICKED, CBN_SELCHANGE, ES_AUTOVSCROLL, ES_MULTILINE, ES_READONLY, IDCANCEL, WS_VSCROLL,
};

const KEY_LABEL: i32 = 300;
const KEY: i32 = 301;
const CLIENT_LABEL: i32 = 302;
const CLIENT: i32 = 303;
const COMMAND_LABEL: i32 = 304;
const COMMAND: i32 = 305;
const MESSAGE: i32 = 306;
const COPY: i32 = 307;
const WIDTH: i32 = 560;
const JSON_CLIENT: usize = 1;

struct Connect<'a> {
    keys: &'a [KeyName],
    initial: Option<&'a KeyName>,
    launcher: &'a Path,
    in_temp: bool,
}

impl Connect<'_> {
    fn command_text(&self, ui: &Controls) -> String {
        let key = ui
            .selected(KEY)
            .and_then(|index| index.checked_sub(1))
            .and_then(|index| self.keys.get(index));
        if ui.selected(CLIENT) == Some(JSON_CLIENT) {
            serde_json::to_string_pretty(&json_config(self.launcher, key)).unwrap_or_default()
        } else {
            codex_command(self.launcher, key)
        }
    }

    fn refresh(&self, ui: &Controls) {
        ui.set_text(COMMAND, &self.command_text(ui).replace('\n', "\r\n"));
    }
}

impl Form for Connect<'_> {
    fn title(&self) -> String {
        t().connect_title.to_owned()
    }

    fn size(&self) -> (i32, i32) {
        (WIDTH, 310)
    }

    fn create(&mut self, ui: &Controls) {
        let text = t();
        let mut keys = vec![text.connect_default_key.to_owned()];
        keys.extend(self.keys.iter().map(ToString::to_string));
        let selected = self
            .initial
            .and_then(|name| self.keys.iter().position(|key| key == name))
            .map_or(0, |index| index + 1);
        ui.label(KEY_LABEL, text.connect_key_label, (16, 18, 100, 20));
        ui.combo(KEY, (124, 14, WIDTH - 140, 24), &keys, selected);
        ui.label(CLIENT_LABEL, text.connect_client_label, (16, 52, 100, 20));
        let clients = [text.client_codex.to_owned(), text.client_json.to_owned()];
        ui.combo(CLIENT, (124, 48, WIDTH - 140, 24), &clients, 0);
        ui.label(COMMAND_LABEL, text.connect_command_label, (16, 86, WIDTH - 32, 20));
        ui.edit(
            COMMAND,
            "",
            (16, 108, WIDTH - 32, 110),
            (ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32 | WS_VSCROLL,
        );
        ui.label(
            MESSAGE,
            if self.in_temp { text.banner_temp } else { "" },
            (16, 226, WIDTH - 32, 36),
        );
        ui.button(COPY, text.button_copy, (WIDTH - 16 - 208, 268, 100, 28), !self.in_temp);
        ui.button(IDCANCEL, text.button_close, (WIDTH - 16 - 100, 268, 100, 28), self.in_temp);
        ui.enable(COPY, !self.in_temp);
        self.refresh(ui);
        ui.focus(KEY);
    }

    fn command(&mut self, ui: &Controls, id: i32, code: u32) -> Option<bool> {
        if (id == KEY || id == CLIENT) && code == CBN_SELCHANGE {
            self.refresh(ui);
        }
        if id == COPY && code == BN_CLICKED && !self.in_temp && copy_text(ui.window, &self.command_text(ui)) {
            ui.set_text(MESSAGE, t().copied);
        }
        None
    }
}

pub fn show(owner: HWND, keys: &[KeyName], initial: Option<&KeyName>, launcher: &Path, in_temp: bool) {
    let mut form = Connect {
        keys,
        initial,
        launcher,
        in_temp,
    };
    run_modal(owner, &mut form);
}
```

- [ ] **Step 4: 接上管理視窗的動作**

在 `tray/src/gui/manager.rs`：

0. 刪除 `struct Manager` 的 `launcher` 欄位上方的兩行（`// Read by `connect` in Task 20, …` 註解與 `#[allow(dead_code)]`）；本步驟的 `connect` 會讀取它。

1. import 加入：

```rust
use crate::gui::connect_dialog;
use crate::gui::dialogs;
use crate::gui::key_dialog::{self, KeyDialogMode, KeyDialogResult};
use crate::keys::secret::Secret;
```

2. 把 `fn command` 換成：

```rust
    fn command(&mut self, id: i32) {
        match id {
            ADD => self.add_key(),
            ROTATE => self.rotate_key(),
            RENAME => self.rename_key(),
            SET_DEFAULT => self.set_default(),
            REMOVE => self.remove_key(),
            CHECK => self.check(),
            CONNECT => self.connect(),
            IMPORT => self.import_legacy(),
            _ => {}
        }
    }
```

3. 在 `impl Manager` 的 `fn check` 之後加入：

```rust
    fn names(&self) -> Vec<KeyName> {
        self.keys.iter().map(|entry| entry.name.clone()).collect()
    }

    fn add_key(&mut self) {
        let has_default = self.keys.iter().any(|entry| entry.is_default);
        let mode = KeyDialogMode::Add {
            existing: self.names(),
        };
        if let Some(result) = key_dialog::show(self.ui.window, mode, !has_default) {
            self.save_from_dialog(result, false);
        }
    }

    fn rotate_key(&mut self) {
        let Some(entry) = self
            .selected_key()
            .and_then(|name| self.keys.iter().find(|entry| entry.name == name))
        else {
            return;
        };
        let mode = KeyDialogMode::Rotate(entry.name.clone());
        let is_default = entry.is_default;
        if let Some(result) = key_dialog::show(self.ui.window, mode, is_default) {
            self.save_from_dialog(result, true);
        }
    }

    fn save_from_dialog(&mut self, result: KeyDialogResult, replace: bool) {
        let KeyDialogResult {
            key,
            probe,
            clear_clipboard,
        } = result;
        let name = key.name.clone();
        match self.services.manager().save_key(key, probe, replace) {
            Ok(()) => {
                if clear_clipboard {
                    gui::clear_clipboard(self.ui.window);
                }
                if probe.is_none() {
                    self.info(t().saved_unchecked);
                }
            }
            Err(error) => self.error(&error.to_string()),
        }
        self.reload(Some(&name));
    }

    fn rename_key(&mut self) {
        let Some(old) = self.selected_key() else {
            return;
        };
        let text = t();
        let label = fill(text.rename_label, &[("name", old.as_str())]);
        let Some(answer) = dialogs::prompt_text(self.ui.window, text.rename_title, &label, old.as_str())
        else {
            return;
        };
        let Some(new) = KeyName::parse(&answer) else {
            self.error(text.invalid_key_name);
            return;
        };
        if new == old {
            return;
        }
        match self.services.manager().rename(&old, &new) {
            Ok(_) => self.info(&fill(
                text.renamed_notice,
                &[("old", old.as_str()), ("new", new.as_str())],
            )),
            Err(error) => self.error(&error.to_string()),
        }
        self.reload(Some(&new));
    }

    fn remove_key(&mut self) {
        let Some(name) = self.selected_key() else {
            return;
        };
        let text = t();
        let question = fill(text.remove_question, &[("name", name.as_str())]);
        let buttons = [text.button_cancel, text.button_remove_confirm];
        if dialogs::ask(self.ui.window, text.remove_title, &question, &buttons, 0) != Some(1) {
            return;
        }
        let manager = self.services.manager();
        let was_default = match manager.remove(&name) {
            Ok(was_default) => was_default,
            Err(error) => {
                self.error(&error.to_string());
                return;
            }
        };
        let others: Vec<KeyName> = self.names().into_iter().filter(|other| *other != name).collect();
        if was_default && !others.is_empty() {
            let mut items = vec![text.no_default_choice.to_owned()];
            items.extend(others.iter().map(ToString::to_string));
            let choice = dialogs::choose(
                self.ui.window,
                text.choose_default_title,
                text.choose_default_label,
                &items,
                0,
            );
            if let Some(next) = choice.and_then(|index| index.checked_sub(1)).and_then(|index| others.get(index)) {
                if let Err(error) = manager.set_default(Some(next)) {
                    self.error(&error.to_string());
                }
            }
        }
        self.reload(None);
    }

    fn connect(&mut self) {
        let names = self.names();
        let initial = self.selected_key();
        connect_dialog::show(
            self.ui.window,
            &names,
            initial.as_ref(),
            &self.launcher,
            self.in_temp,
        );
    }

    fn import_legacy(&mut self) {
        let text = t();
        let Some(legacy) = UserEnvironment.read() else {
            self.reload(None);
            return;
        };
        // The variable was typed by hand; clean and validate it like any other entry path
        // before it reaches the Authorization header or Credential Manager.
        let Some(secret) = Secret::from_input(legacy.expose()) else {
            self.error(text.key_input_invalid);
            return;
        };
        drop(legacy);
        let Some(answer) =
            dialogs::prompt_text(self.ui.window, text.import_title, text.import_name_label, "imported")
        else {
            return;
        };
        let Some(name) = KeyName::parse(&answer) else {
            self.error(text.invalid_key_name);
            return;
        };
        let probe = gui::busy(self.ui.window, || GpuTwProber.probe(&secret));
        let buttons = [text.button_back, text.button_save_anyway];
        if probe == Probe::Rejected
            && dialogs::ask(self.ui.window, text.rejected_title, text.rejected_question, &buttons, 0)
                != Some(1)
        {
            return;
        }
        let recorded = (probe != Probe::Unreachable).then_some(probe);
        let imported = self.services.manager().import(secret, name.clone(), recorded);
        if let Err(error) = imported {
            self.error(&error.to_string());
            self.reload(None);
            return;
        }
        let question = fill(text.import_delete_question, &[("name", name.as_str())]);
        let choices = [text.button_keep, text.button_delete];
        if dialogs::ask(self.ui.window, text.import_title, &question, &choices, 0) == Some(1) {
            if let Err(error) = UserEnvironment.remove() {
                self.error(&error.to_string());
            }
        }
        self.reload(Some(&name));
    }
```

- [ ] **Step 5: 建置與手動確認**

```powershell
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml
cargo +1.91.0 build --locked --manifest-path tray/Cargo.toml
$env:GPUTW_MCP_INSTANCE = 'manual-ui'
Start-Process tray/target/debug/gputw-mcp.exe
```

依序確認：
1. 「新增金鑰…」：名稱輸入大寫會自動轉小寫；金鑰欄只顯示圓點，下方顯示「已輸入：gputw_live_…xxxx（N 字元）」；貼上 `Bearer "gputw_live_…"` 也只計入金鑰本身。按「儲存」出現忙碌游標；假金鑰得到 401 時出現「金鑰無效」詢問，預設按鈕為「返回修改」，按 Enter 回到對話框且欄位保留；選「仍要儲存」後清單出現該金鑰，狀態「金鑰無效」。拔掉網路再新增，顯示「無法連線 GPUtw，金鑰已儲存，狀態為「未檢查」」。勾選「儲存後清除剪貼簿」時，儲存後剪貼簿為空。
2. 名稱重複或不合規則時，對話框下方顯示原因並保持開啟。
3. 「更換金鑰…」：名稱唯讀；儲存後到期日清空、金鑰結尾改變。更換預設金鑰時，「設為預設金鑰」已勾選且停用；更換非預設金鑰時可勾選。
4. 「重新命名…」：改名後出現提醒，提到 `--key 舊名稱` 要改成 `--key 新名稱`。
5. 「移除…」：確認框預設按鈕為「取消」，說明只從這台電腦刪除；移除預設金鑰且還有其他金鑰時，接著詢問改用哪支（第一項「不設定預設金鑰」）。
6. 「連接到 AI 工具…」：選預設金鑰時指令不含 `--key`；選具名金鑰時含 `--key <名稱>`；選 JSON 時顯示多行 JSON；指令中沒有金鑰；「複製」後顯示「已複製。」並可貼到記事本。把整個 `tray/target/debug` 複製到 `%TEMP%` 下執行時，紅色橫幅出現，「複製」停用。
7. `UserEnvironment` 一律讀寫真正的 `HKCU\Environment`，不分測試群組，所以先保存現有值：`$savedLegacy = [Environment]::GetEnvironmentVariable('GPUTW_API_KEY','User')`。在使用者環境變數設定 `GPUTW_API_KEY`（`[Environment]::SetEnvironmentVariable('GPUTW_API_KEY','gputw_live_legacy_0001','User')`）後重新開啟視窗，按「匯入為具名金鑰…」，名稱預設 `imported`；匯入後詢問是否刪除，預設按鈕為「保留」；選「刪除」後橫幅消失，`[Environment]::GetEnvironmentVariable('GPUTW_API_KEY','User')` 為空。
8. 取消或儲存後再次開啟「新增金鑰…」或「更換金鑰…」，金鑰欄是空的。

清理（`$savedLegacy` 有值時還原原本的使用者環境變數）：

```powershell
& tray/target/debug/gputw-mcp-cli.exe --json key list
# 對每支列出的金鑰執行：& tray/target/debug/gputw-mcp-cli.exe key remove <名稱> --yes
if ($savedLegacy) { [Environment]::SetEnvironmentVariable('GPUTW_API_KEY', $savedLegacy, 'User') }
Remove-Variable savedLegacy -ErrorAction SilentlyContinue
Remove-Item Env:GPUTW_MCP_INSTANCE
Remove-Item -Recurse -Force (Join-Path $env:LOCALAPPDATA 'GPUtw-MCP\manual-ui') -ErrorAction SilentlyContinue
```

- [ ] **Step 6: 檢查並 commit**

Run：三個 Global Constraints 檢查指令。

```powershell
git add tray/src/text.rs tray/src/gui/mod.rs tray/src/gui/manager.rs tray/src/gui/key_dialog.rs tray/src/gui/connect_dialog.rs
git commit -m "Add, replace, rename, remove, import and connect keys from the manager window" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 21: 打包、整合測試與 README

**Files:**
- Modify: `package-windows.ps1:17,41-48,70-75,77-78`
- Modify: `tests/test_portable.py`
- Modify: `README.md`, `README.zh-TW.md`, `README.ja.md`, `README.ko.md`

**Interfaces:**
- Consumes: 兩個執行檔的全部行為（Task 4-20）。
- Produces: 套件內多了 `gputw-mcp-cli.exe`；整合測試 `KeyManagementTests`；四種語言的 README 說明具名金鑰。

- [ ] **Step 1: 打包 CLI**

在 `package-windows.ps1`：

1. 在 `$launcher = Join-Path $repo 'tray/target/release/gputw-mcp.exe'` 下一行加入：

```powershell
$cli = Join-Path $repo 'tray/target/release/gputw-mcp-cli.exe'
```

2. 在 `$files = [ordered]@{` 的 `'gputw-mcp.exe' = $launcher` 下一行加入：

```powershell
        'gputw-mcp-cli.exe' = $cli
```

3. 把

```powershell
    if (-not (Test-Path -LiteralPath $launcher -PathType Leaf)) { throw "Missing launcher at $launcher" }
    if ($SkipBuild -and (Get-Item -LiteralPath $launcher).LastWriteTimeUtc -lt
        (Get-Item -LiteralPath $upstreamPath).LastWriteTimeUtc) {
        throw 'The launcher predates upstream.json. Rebuild before using -SkipBuild.'
    }
```

換成

```powershell
    foreach ($binary in $launcher, $cli) {
        if (-not (Test-Path -LiteralPath $binary -PathType Leaf)) { throw "Missing launcher at $binary" }
        if ($SkipBuild -and (Get-Item -LiteralPath $binary).LastWriteTimeUtc -lt
            (Get-Item -LiteralPath $upstreamPath).LastWriteTimeUtc) {
            throw 'The launcher predates upstream.json. Rebuild before using -SkipBuild.'
        }
    }
```

4. 把 `foreach ($relative in 'gputw-mcp.exe', 'runtime/node.exe') {` 換成：

```powershell
    foreach ($relative in 'gputw-mcp.exe', 'gputw-mcp-cli.exe', 'runtime/node.exe') {
```

`cargo build --locked --release` 會建置所有 `[[bin]]`，不需要改建置指令。

- [ ] **Step 2: 寫整合測試**

在 `tests/test_portable.py`：

1. import 區在 `import os` 後加入 `import shutil`。
2. 在 `TIMEOUT = 12` 下一行加入：

```python
CLI = EXE.with_name("gputw-mcp-cli.exe")
```

3. 在 `def wait_for(…)` 函式之後、`class Session` 之前加入：

```python
def isolated_env(instance):
    env = {key: value for key, value in os.environ.items() if not key.startswith("GPUTW_")}
    env["GPUTW_MCP_INSTANCE"] = instance
    return env


def run_cli(instance, *arguments, stdin=None):
    # Without piped input, use NUL so the CLI never waits on the test runner's console.
    options = {"input": stdin} if stdin is not None else {"stdin": subprocess.DEVNULL}
    return subprocess.run(
        [str(CLI), "--json", *arguments],
        env=isolated_env(instance),
        capture_output=True,
        text=True,
        encoding="utf-8",
        timeout=30,
        **options,
    )


def delete_registry_tree(path):
    import winreg

    try:
        key = winreg.OpenKey(winreg.HKEY_CURRENT_USER, path, 0, winreg.KEY_ALL_ACCESS)
    except FileNotFoundError:
        return
    with key:
        while True:
            try:
                child = winreg.EnumKey(key, 0)
            except OSError:
                break
            delete_registry_tree(f"{path}\\{child}")
    winreg.DeleteKey(winreg.HKEY_CURRENT_USER, path)
```

4. 把 `class Session` 的 `__init__` 開頭

```python
    def __init__(self, instance):
        env = {key: value for key, value in os.environ.items() if not key.startswith("GPUTW_")}
        env["GPUTW_MCP_INSTANCE"] = instance
        self.process = subprocess.Popen(
            [str(EXE), "--stdio"],
            env=env,
```

換成

```python
    def __init__(self, instance, *arguments):
        self.process = subprocess.Popen(
            [str(EXE), "--stdio", *arguments],
            env=isolated_env(instance),
```

5. 在 `if __name__ == "__main__":` 之前加入：

```python
@unittest.skipUnless(os.name == "nt", "This integration test requires Windows.")
class KeyManagementTests(unittest.TestCase):
    def setUp(self):
        self.assertTrue(CLI.is_file(), f"CLI not found at {CLI}")
        self.instance = f"test-{uuid4().hex}"
        self.addCleanup(self.remove_instance_state)

    def remove_instance_state(self):
        listing = run_cli(self.instance, "key", "list")
        if listing.returncode == 0:
            for key in json.loads(listing.stdout)["keys"]:
                run_cli(self.instance, "key", "remove", key["name"], "--yes")
        shutil.rmtree(
            Path(os.environ["LOCALAPPDATA"]) / "GPUtw-MCP" / self.instance, ignore_errors=True
        )
        delete_registry_tree(f"Software\\GPUtw-MCP\\Instances\\{self.instance}")

    def add_key(self, name, *options):
        secret = f"gputw_live_{uuid4().hex}"
        added = run_cli(
            self.instance, "key", "add", name, "--stdin", "--no-check", *options,
            stdin=secret + "\n",
        )
        self.assertEqual(added.returncode, 0, added.stderr)
        self.assertNotIn(secret, added.stdout + added.stderr)
        return secret

    def test_cli_adds_lists_and_removes_a_key(self):
        secret = self.add_key("itest", "--default")
        keys = json.loads(run_cli(self.instance, "key", "list").stdout)["keys"]
        self.assertEqual(
            [(key["name"], key["default"], key["tail"]) for key in keys],
            [("itest", True, secret[-4:])],
        )
        self.assertEqual(run_cli(self.instance, "key", "remove", "itest").returncode, 2)
        removed = run_cli(self.instance, "key", "remove", "itest", "--yes")
        self.assertEqual(removed.returncode, 0, removed.stderr)
        self.assertEqual(json.loads(run_cli(self.instance, "key", "list").stdout)["keys"], [])

    def test_key_arguments_are_refused_without_echo(self):
        secret = f"gputw_live_{uuid4().hex}"
        for command in (
            [str(CLI), "key", "add", "x", secret],
            [str(EXE), "--stdio", "--key", secret],
        ):
            result = subprocess.run(
                command,
                env=isolated_env(self.instance),
                stdin=subprocess.DEVNULL,
                capture_output=True,
                text=True,
                encoding="utf-8",
                timeout=30,
            )
            self.assertEqual(result.returncode, 2, command[0])
            self.assertNotIn(secret[len("gputw_live_"):], result.stdout + result.stderr)

    def test_missing_named_key_refuses_to_start(self):
        result = subprocess.run(
            [str(EXE), "--stdio", "--key", "missing"],
            env=isolated_env(self.instance),
            input="",
            capture_output=True,
            text=True,
            encoding="utf-8",
            timeout=30,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("gputw-mcp-cli key add missing", result.stderr)

    def test_connections_report_the_named_key(self):
        self.add_key("itest")
        session = Session(self.instance, "--key", "itest")
        self.addCleanup(session.cleanup)
        session.initialize()

        def connections():
            return json.loads(run_cli(self.instance, "connections").stdout)["connections"]

        listed = wait_for(connections, "the connection to be registered")
        self.assertEqual(
            [(item["pid"], item["key"], item["source"]) for item in listed],
            [(session.process.pid, "itest", "flag")],
        )
        session.close()
        wait_for(lambda: not connections(), "the connection entry to disappear")
```

- [ ] **Step 3: 打包並跑全部測試**

```powershell
.\package-windows.ps1
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml
python -m unittest discover -s tests -v
Get-ChildItem dist/GPUtw-MCP/*.exe | Select-Object Name
```

Expected：打包成功；`cargo test` 全部 PASS；Python 5 個測試 PASS（`test_stdio_and_tray_share_lifecycle` 與 4 個 `KeyManagementTests`，`test_missing_named_key_refuses_to_start` 約需 6 秒，因為沒有圖示時暫時圖示會顯示通知）；`dist/GPUtw-MCP` 有 `gputw-mcp.exe` 與 `gputw-mcp-cli.exe`。整合測試需要互動登入的 Windows 工作階段（認證管理員與通知區）。

- [ ] **Step 4: 更新 README.md**

1. 在「Quick start」把第 3 步之後的三段（從 `Public catalog queries work without a key.` 開始，到 `…use it only when your client cannot set per-server environment variables.` 結束，包含中間的 PowerShell 區塊）整段換成：

````markdown
### API keys

Public catalog queries work without a key. For account tools, save your GPUtw API key as a named key. Double-click `gputw-mcp.exe` to open **GPUtw MCP Manager**, choose **Add key…**, then use **Connect to AI tool…** to copy a registration command. The command names the key and never contains it. From PowerShell, use `gputw-mcp-cli.exe` instead.

```powershell
.\gputw-mcp-cli.exe key add school --default
codex mcp add gputw '--' (Join-Path $PWD 'gputw-mcp.exe') --stdio --key school
```

Named keys are stored in Windows Credential Manager for your Windows account. Each connection uses the first of these that exists: the key named by `--key` (the connection refuses to start if that key is missing), `GPUTW_API_KEY` set for this server in the MCP client, the default key, and the `GPUTW_API_KEY` user environment variable. Run `.\gputw-mcp-cli.exe key resolve` to see which one applies. If an AI tool starts the launcher in a sandbox that cannot read Credential Manager, set `GPUTW_API_KEY` for this server in the client instead.

The `GPUTW_API_KEY` user environment variable stores the key as plain text in the registry and passes it to every program you start. The manager window offers to import it as a named key.

Run `.\gputw-mcp-cli.exe` with no arguments to list every command. Add `--json` for machine-readable output.
````

2. 在「Security notes」清單最後加入：

```markdown
- `gputw-mcp.exe` and `gputw-mcp-cli.exe` load run-time DLLs from System32 only. They refuse command-line arguments that contain an API key, and they show only the last four characters of a key.
```

3. 把「Notification area」表格的三列選單項目換成以下五列（選單文字隨 Windows 顯示語言顯示繁體中文或英文）：

```markdown
| **Key: …** | Names the key this connection uses, and flags it when GPUtw rejects it or its expiry date is near. |
| **Manage…** | Opens GPUtw MCP Manager. |
| **Stop GPUtw MCP** | Stops every local MCP session started by this package and removes the icon. Cloud GPU instances keep running. |
| **Check upstream updates** | Checks the official GitHub and npm versions immediately. |
| **Upstream release notes** | Opens the GPUtw GitHub Releases page. |
```

並在表格後那段（`Clients in the same Windows session share one icon.` 開頭）之前加入一段：

```markdown
Menus and notifications use Traditional Chinese when the Windows display language is Traditional Chinese, and English otherwise. Notifications also report a named key that is missing or rejected, and remind you 14 days before, 3 days before, and on a key's expiry date.
```

4. 把「Build and test」最後一段換成：

```markdown
The build produces `dist/GPUtw-MCP`, which contains `gputw-mcp.exe` and `gputw-mcp-cli.exe`, and `dist/GPUtw-MCP-windows-x64.zip`. The desktop integration test needs Python 3.10+ and an interactive Windows session with Explorer running. It checks MCP initialization, tray registration, multi-client shutdown, reconnection, and named keys in an isolated test group.
```

- [ ] **Step 5: 更新 README.zh-TW.md**

1. 「快速開始」第 3 步之後的三段（從 `公開 GPU 目錄可免金鑰查詢。` 到 `…請只在用戶端無法個別設定環境變數時使用。`，含 PowerShell 區塊）換成：

````markdown
### 金鑰

公開 GPU 目錄可免金鑰查詢。使用帳號專用工具前，請把 GPUtw 金鑰存成具名金鑰：點兩下 `gputw-mcp.exe` 開啟「GPUtw MCP 管理」，按「新增金鑰…」，再用「連接到 AI 工具…」複製登錄指令。指令只寫金鑰名稱，不含金鑰本身。也可以在 PowerShell 使用 `gputw-mcp-cli.exe`：

```powershell
.\gputw-mcp-cli.exe key add school --default
codex mcp add gputw '--' (Join-Path $PWD 'gputw-mcp.exe') --stdio --key school
```

具名金鑰存放在目前 Windows 帳號的認證管理員。每個連線依序採用第一個存在的金鑰：`--key` 指定的金鑰（找不到時拒絕啟動）、MCP 用戶端為這個伺服器設定的 `GPUTW_API_KEY`、預設金鑰、使用者環境變數 `GPUTW_API_KEY`。執行 `.\gputw-mcp-cli.exe key resolve` 可以查看目前會用哪一個。若 AI 工具在無法讀取認證管理員的沙箱中啟動本程式，請改在用戶端為這個伺服器設定 `GPUTW_API_KEY`。

使用者環境變數 `GPUTW_API_KEY` 會把金鑰以明文存放在登錄檔，並傳給你啟動的每個程式。管理視窗會提供匯入為具名金鑰的選項。

不帶參數執行 `.\gputw-mcp-cli.exe` 會列出所有指令；加上 `--json` 會輸出供程式讀取的格式。
````

2. 「安全注意事項」最後加入：

```markdown
- `gputw-mcp.exe` 與 `gputw-mcp-cli.exe` 只從 System32 載入執行期 DLL，拒絕含有金鑰的命令列參數，畫面上只顯示金鑰的最後 4 碼。
```

3. 「通知區圖示」表格在 `| 綠燈 |` 那列之後、`| **關閉 GPUtw MCP** |` 之前加入：

```markdown
| **金鑰：…** | 這個連線使用的金鑰；GPUtw 拒絕這支金鑰或接近到期日時會加註。 |
| **管理…** | 開啟「GPUtw MCP 管理」。 |
```

並在 `同一個 Windows 工作階段的用戶端共用一個圖示。` 那段之前加入：

```markdown
Windows 顯示語言為繁體中文時，選單與通知使用繁體中文，其他語言一律使用英文。具名金鑰找不到或被 GPUtw 拒絕時會跳出通知；到期日前 14 天、3 天與當天也會各提醒一次。
```

4. 「建置與測試」最後一段換成：

```markdown
產物位於 `dist/GPUtw-MCP`（含 `gputw-mcp.exe` 與 `gputw-mcp-cli.exe`）和 `dist/GPUtw-MCP-windows-x64.zip`。桌面整合測試需要 Python 3.10 以上，以及已登入且檔案總管正在運作的 Windows 工作階段。測試涵蓋 MCP 初始化、圖示註冊、多用戶端關閉、重新連線，以及在獨立測試群組中的具名金鑰。
```

- [ ] **Step 6: 更新 README.ja.md**

日文與韓文的 Windows 會顯示英文介面，所以以英文標示介面文字。

1. 「クイックスタート」第 3 步之後的三段（從 `公開カタログは API キーなしで取得できます。` 到 `…設定できない場合にだけ使ってください。`，含 PowerShell 區塊）換成：

````markdown
### API キー

公開カタログは API キーなしで取得できます。アカウント向けのツールを使うには、GPUtw の API キーを名前付きキーとして保存します。`gputw-mcp.exe` をダブルクリックして **GPUtw MCP Manager** を開き、**Add key…** でキーを保存してから、**Connect to AI tool…** で登録コマンドをコピーしてください。コマンドに入るのはキーの名前だけで、キーそのものは入りません。PowerShell からは `gputw-mcp-cli.exe` を使います。

```powershell
.\gputw-mcp-cli.exe key add school --default
codex mcp add gputw '--' (Join-Path $PWD 'gputw-mcp.exe') --stdio --key school
```

名前付きキーは、使用中の Windows アカウントの資格情報マネージャーに保存されます。接続ごとに、次のうち最初に見つかったものを使います。`--key` で指定したキー（見つからない場合は接続を開始しません）、MCP クライアントでこのサーバーに設定した `GPUTW_API_KEY`、既定のキー、ユーザー環境変数 `GPUTW_API_KEY` の順です。どれが使われるかは `.\gputw-mcp-cli.exe key resolve` で確認できます。AI ツールが資格情報マネージャーを読めないサンドボックスでランチャーを起動する場合は、クライアントでこのサーバーに `GPUTW_API_KEY` を設定してください。

ユーザー環境変数 `GPUTW_API_KEY` はキーを平文でレジストリに保存し、起動するすべてのプログラムに渡します。管理ウィンドウから名前付きキーとして取り込めます。

引数なしで `.\gputw-mcp-cli.exe` を実行するとすべてのコマンドが表示されます。`--json` を付けるとプログラムで読み取りやすい形式で出力します。
````

2. 「セキュリティ上の注意」清單最後加入：

```markdown
- `gputw-mcp.exe` と `gputw-mcp-cli.exe` は、実行時に読み込む DLL を System32 からのみ探します。API キーを含むコマンドライン引数は受け付けず、画面にはキーの末尾 4 文字だけを表示します。
```

3. 「通知領域」表格的三列選單項目換成：

```markdown
| **Key: …** | この接続で使っているキーを示し、GPUtw に拒否された場合や有効期限が近い場合は注記します。 |
| **Manage…** | GPUtw MCP Manager を開きます。 |
| **Stop GPUtw MCP** | このパッケージで起動したローカルの MCP セッションをすべて終了し、アイコンを消します。クラウド上の GPU インスタンスは稼働を続けます。 |
| **Check upstream updates** | GitHub と npm の公式バージョンをすぐに確認します。 |
| **Upstream release notes** | GPUtw の GitHub Releases ページを開きます。 |
```

並在 `同じ Windows セッション内のクライアントは` 那段之前加入：

```markdown
メニューと通知は、Windows の表示言語が繁体字中国語の場合は繁体字中国語、それ以外は英語で表示されます。名前付きキーが見つからない場合や GPUtw に拒否された場合は通知が表示されます。有効期限の 14 日前、3 日前、当日にもそれぞれ 1 回通知します。
```

4. 「ビルドとテスト」最後一段換成：

```markdown
ビルドすると、`gputw-mcp.exe` と `gputw-mcp-cli.exe` を含む `dist/GPUtw-MCP` と、`dist/GPUtw-MCP-windows-x64.zip` が生成されます。デスクトップ統合テストには Python 3.10 以降と、サインイン済みでエクスプローラーが起動している Windows セッションが必要です。MCP の初期化、通知領域へのアイコン登録、複数クライアントの一括終了、再接続に加えて、独立したテストグループでの名前付きキーを確認します。
```

- [ ] **Step 7: 更新 README.ko.md**

1. 「빠른 시작」第 3 步之後的三段（從 `공개 카탈로그는 API 키 없이 조회할 수 있습니다.` 到 `…설정할 수 없을 때만 사용하세요.`，含 PowerShell 區塊）換成：

````markdown
### API 키

공개 카탈로그는 API 키 없이 조회할 수 있습니다. 계정 관련 도구를 사용하려면 GPUtw API 키를 이름 있는 키로 저장하세요. `gputw-mcp.exe`를 두 번 클릭해 **GPUtw MCP Manager**를 열고 **Add key…**로 키를 저장한 다음, **Connect to AI tool…**에서 등록 명령을 복사합니다. 명령에는 키 이름만 들어가고 키 자체는 들어가지 않습니다. PowerShell에서는 `gputw-mcp-cli.exe`를 사용합니다.

```powershell
.\gputw-mcp-cli.exe key add school --default
codex mcp add gputw '--' (Join-Path $PWD 'gputw-mcp.exe') --stdio --key school
```

이름 있는 키는 현재 Windows 계정의 자격 증명 관리자에 저장됩니다. 각 연결은 다음 중 처음 찾은 키를 사용합니다. `--key`로 지정한 키(없으면 연결을 시작하지 않음), MCP 클라이언트에서 이 서버에 설정한 `GPUTW_API_KEY`, 기본 키, 사용자 환경 변수 `GPUTW_API_KEY` 순입니다. 어떤 키가 쓰이는지는 `.\gputw-mcp-cli.exe key resolve`로 확인할 수 있습니다. AI 도구가 자격 증명 관리자를 읽을 수 없는 샌드박스에서 런처를 시작한다면 클라이언트에서 이 서버에 `GPUTW_API_KEY`를 설정하세요.

사용자 환경 변수 `GPUTW_API_KEY`는 키를 레지스트리에 평문으로 저장하고 실행하는 모든 프로그램에 전달합니다. 관리 창에서 이름 있는 키로 가져올 수 있습니다.

인수 없이 `.\gputw-mcp-cli.exe`를 실행하면 모든 명령이 표시됩니다. `--json`을 붙이면 프로그램이 읽기 쉬운 형식으로 출력합니다.
````

2. 「보안 참고 사항」最後加入：

```markdown
- `gputw-mcp.exe`와 `gputw-mcp-cli.exe`는 실행 중에 불러오는 DLL을 System32에서만 찾습니다. API 키가 들어 있는 명령줄 인수는 거부하며, 화면에는 키의 마지막 4자만 표시합니다.
```

3. 「알림 영역」表格的三列選單項目換成：

```markdown
| **Key: …** | 이 연결이 사용하는 키를 표시하고, GPUtw가 키를 거부했거나 만료일이 가까우면 함께 알려 줍니다. |
| **Manage…** | GPUtw MCP Manager를 엽니다. |
| **Stop GPUtw MCP** | 이 패키지가 시작한 로컬 MCP 세션을 모두 종료하고 아이콘을 제거합니다. 클라우드 GPU 인스턴스는 계속 실행됩니다. |
| **Check upstream updates** | GitHub와 npm에서 공식 버전을 즉시 확인합니다. |
| **Upstream release notes** | GPUtw GitHub Releases 페이지를 엽니다. |
```

並在 `같은 Windows 세션에 있는 클라이언트는` 那段之前加入：

```markdown
메뉴와 알림은 Windows 표시 언어가 번체 중국어이면 번체 중국어로, 그 밖의 언어에서는 영어로 표시됩니다. 이름 있는 키를 찾을 수 없거나 GPUtw가 키를 거부하면 알림이 표시됩니다. 만료일 14일 전, 3일 전, 당일에도 한 번씩 알립니다.
```

4. 「빌드 및 테스트」最後一段換成：

```markdown
빌드 결과물은 `gputw-mcp.exe`와 `gputw-mcp-cli.exe`가 들어 있는 `dist/GPUtw-MCP`와 `dist/GPUtw-MCP-windows-x64.zip`입니다. 데스크톱 통합 테스트에는 Python 3.10 이상과, 로그인되어 있고 파일 탐색기가 실행 중인 Windows 세션이 필요합니다. 이 테스트는 MCP 초기화, 알림 영역 아이콘 등록, 여러 클라이언트를 사용한 종료, 재연결과 함께 독립된 테스트 그룹에서 이름 있는 키를 확인합니다.
```

- [ ] **Step 8: 依實測結果調整 README**

打開 `docs/superpowers/spikes/2026-12-08-credread-codex-sandbox.md` 的結論：
- 結論 A：四份 README 的「若 AI 工具在無法讀取認證管理員的沙箱中啟動本程式…」那句保留（仍適用於其他 AI 工具）。
- 結論 B 或 C：在四份 README 的同一段最後各加一句實測結果，英文為 `Codex's sandboxed shell commands cannot read Credential Manager, so run gputw-mcp-cli.exe from a regular terminal or use the manager window.`（結論 B）或 `Codex cannot read Credential Manager when it starts MCP servers, so set GPUTW_API_KEY for this server in Codex.`（結論 C），其他三種語言依前面段落的用詞翻譯。

- [ ] **Step 9: 最終檢查並 commit**

```powershell
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all -- --check
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml
cargo +1.91.0 clippy --locked --manifest-path tray/Cargo.toml --all-targets -- -D warnings
git status --short
```

Expected：三個指令通過；`git status` 只列出本任務修改的檔案，`Cargo.lock` 沒有變動。

```powershell
git add package-windows.ps1 tests/test_portable.py README.md README.zh-TW.md README.ja.md README.ko.md
git commit -m "Package gputw-mcp-cli.exe, test named keys and document key management" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

## 規格對照

| 規格 | 任務 |
| --- | --- |
| 1 第 1 期範圍 | Task 1-21 |
| 2.1 兩個執行檔、互相指引、只加 feature | Task 2、4、21 |
| 2.2 介面語言、公告語言與狀態頁路徑、字串集中 | Task 3（之後每個任務加字串） |
| 2.3 管理視窗：單一實例、進入點、`CreateProcessW` 不繼承控制代碼、Common Controls 6 與 PerMonitorV2 | Task 4、14、19 |
| 2.4 本機資料、暫存檔再改名、測試群組子資料夾 | Task 5、8 |
| 3.1 認證管理員存放、名稱規則、唯一依據、輪替重設 | Task 6、7、8、11 |
| 3.2 選用順序、`--key` 找不到時拒絕並通知、一律寫入 worker | Task 12、15 |
| 3.3 到期日、探測、檢測時機、無效或過期仍啟動並通知、14／3／0 天提醒 | Task 9、10、11、15、17、19 |
| 3.4 連線登記（揮發性、不含祕密、驗證 PID 與建立時間、清除控制與雙向字元） | Task 13、15 |
| 3.5 CLI 全部指令、結束碼、`--json` 與 `schemaVersion` | Task 17、18 |
| 3.6 管理視窗金鑰分頁全部元素與對話框 | Task 16、19、20 |
| 3.7 通知區選單的金鑰行與「管理…」 | Task 14、15 |
| 6 安全規則（DLL、參數、只顯示 4 碼、清零、固定主機與不轉址） | Task 2、4、6、9、16、20 |
| 8 單元測試與整合測試、沙箱實測 | Task 1、各任務測試、Task 21 |
