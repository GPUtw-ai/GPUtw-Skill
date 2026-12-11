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
    secret_argument: "金鑰不能放在命令列參數。請改用 gputw-mcp-cli key add <名稱>，或在「GPUtw MCP 管理」新增金鑰。", "Do not pass an API key as a command-line argument. Use gputw-mcp-cli key add <name>, or add the key in GPUtw MCP Manager.";
    use_cli: "金鑰與 Skill 指令請改用同一個資料夾裡的 gputw-mcp-cli.exe，例如：\ngputw-mcp-cli key list", "Run key and skill commands with gputw-mcp-cli.exe from the same folder, for example:\ngputw-mcp-cli key list";
    cli_no_stdio: "gputw-mcp-cli.exe 不提供 MCP 連線。請在 MCP 用戶端把命令設為 gputw-mcp.exe，參數為 --stdio。", "gputw-mcp-cli.exe does not serve MCP. Set the MCP client command to gputw-mcp.exe with the --stdio argument.";
    gui_usage: "用法：gputw-mcp.exe --stdio [--key <名稱>] | --keys | --version | --check-updates", "Usage: gputw-mcp.exe --stdio [--key <name>] | --keys | --version | --check-updates";
    cli_usage: "用法：gputw-mcp-cli [--json] <指令>\n\n  key list [--check]\n  key add <名稱> [--expires <yyyy-mm-dd>|never] [--default] [--stdin] [--no-check]\n  key rotate <名稱> [--expires <yyyy-mm-dd>|never] [--default] [--stdin] [--no-check]\n  key rename <舊名稱> <新名稱>\n  key remove <名稱> [--yes]\n  key default [<名稱>|--clear]\n  key check [<名稱>|--all]\n  key expires <名稱> <yyyy-mm-dd>|never\n  key command [<名稱>] [--client codex|json]\n  key resolve [--key <名稱>]\n  key import-env [--name <名稱>] [--remove-env] [--no-check]\n  skill install <專案資料夾> [--agent claude,codex,gemini]\n  skill update <專案資料夾> [--force <檔案>]… [--force-all] [--downgrade]\n  skill update --all [--force-all]\n  skill status [<專案資料夾>]\n  skill diff <專案資料夾> [<檔案>]\n  skill pin <專案資料夾>\n  skill unpin <專案資料夾>\n  skill list\n  connections\n  --version", "Usage: gputw-mcp-cli [--json] <command>\n\n  key list [--check]\n  key add <name> [--expires <yyyy-mm-dd>|never] [--default] [--stdin] [--no-check]\n  key rotate <name> [--expires <yyyy-mm-dd>|never] [--default] [--stdin] [--no-check]\n  key rename <old-name> <new-name>\n  key remove <name> [--yes]\n  key default [<name>|--clear]\n  key check [<name>|--all]\n  key expires <name> <yyyy-mm-dd>|never\n  key command [<name>] [--client codex|json]\n  key resolve [--key <name>]\n  key import-env [--name <name>] [--remove-env] [--no-check]\n  skill install <project-folder> [--agent claude,codex,gemini]\n  skill update <project-folder> [--force <file>]… [--force-all] [--downgrade]\n  skill update --all [--force-all]\n  skill status [<project-folder>]\n  skill diff <project-folder> [<file>]\n  skill pin <project-folder>\n  skill unpin <project-folder>\n  skill list\n  connections\n  --version";
    status_unchecked: "未檢查", "Not checked";
    status_valid: "有效", "Valid";
    status_forbidden: "權限不足", "Missing permission";
    status_rejected: "金鑰無效", "Rejected";
    status_expired: "已過到期日", "Past expiry date";
    status_expiring: "{days} 天後到期", "Expires in {days} days";
    status_expires_today: "今天到期", "Expires today";
    key_not_found: "找不到金鑰「{name}」。", "Key “{name}” was not found.";
    key_exists: "已經有名為「{name}」的金鑰。要換成新的金鑰，請用「更換金鑰」或 key rotate。", "A key named “{name}” already exists. Use Replace key or key rotate to change it.";
    vault_unavailable: "無法使用 Windows 認證管理員。若在 AI 工具的沙箱中執行，請改在一般終端機或管理視窗操作。", "Windows Credential Manager is unavailable. If you are inside an AI tool's sandbox, use a regular terminal or the manager window instead.";
    source_flag: "--key 參數", "--key argument";
    source_client_env: "用戶端的 GPUTW_API_KEY", "GPUTW_API_KEY from the client";
    source_default: "預設金鑰", "Default key";
    source_registry: "使用者環境變數 GPUTW_API_KEY", "GPUTW_API_KEY user variable";
    source_none: "無（只能查詢公開目錄）", "None (public catalog only)";
    key_missing_refuse: "找不到具名金鑰「{name}」，連線沒有啟動。請執行 gputw-mcp-cli key add {name} 新增這支金鑰，再重新連線。若 MCP 用戶端在沙箱中以另一個帳號啟動本程式，它看不到你的金鑰，請改在用戶端設定 GPUTW_API_KEY。", "Named key “{name}” was not found, so the connection did not start. Run gputw-mcp-cli key add {name} to add it, then reconnect. If the MCP client starts this program in a sandbox under another account, it cannot see your keys; set GPUTW_API_KEY in the client instead.";
    key_unreadable_refuse: "無法從 Windows 認證管理員讀取金鑰「{name}」（{error}），連線沒有啟動。若 MCP 用戶端在沙箱中啟動本程式，請改在用戶端設定 GPUTW_API_KEY。", "Could not read key “{name}” from Windows Credential Manager ({error}), so the connection did not start. If the MCP client starts this program in a sandbox, set GPUTW_API_KEY in the client instead.";
    menu_manage: "管理…", "Manage…";
    tray_key_named: "金鑰：{name}", "Key: {name}";
    tray_key_named_state: "金鑰：{name}（{state}）", "Key: {name} ({state})";
    tray_key_client_env: "金鑰：用戶端設定的 GPUTW_API_KEY", "Key: GPUTW_API_KEY from the client";
    tray_key_registry: "金鑰：使用者環境變數 GPUTW_API_KEY", "Key: GPUTW_API_KEY user variable";
    tray_key_none: "金鑰：未設定（只能查詢公開目錄）", "Key: none (public catalog only)";
    invalid_key_name: "金鑰名稱只能用小寫英文字母、數字、底線和連字號，以字母或數字開頭，最多 32 個字元。", "Key names use lowercase letters, digits, underscores and hyphens, start with a letter or digit, and have at most 32 characters.";
    notice_key_missing_title: "找不到金鑰「{name}」", "Key “{name}” not found";
    notice_key_missing_body: "MCP 連線沒有啟動。請執行 gputw-mcp-cli key add {name}，或在 GPUtw MCP 管理新增這支金鑰。", "The MCP connection did not start. Run gputw-mcp-cli key add {name}, or add the key in GPUtw MCP Manager.";
    notice_key_unreadable_body: "無法讀取這支金鑰，MCP 連線沒有啟動。請在 GPUtw MCP 管理檢查金鑰「{name}」，必要時用「更換金鑰」重新輸入。", "The key could not be read, so the MCP connection did not start. Check key “{name}” in GPUtw MCP Manager, and use Replace key to enter it again if needed.";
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
    button_ok: "確定", "OK";
    button_cancel: "取消", "Cancel";
    button_save: "儲存", "Save";
    secret_prompt_title: "輸入金鑰", "Enter API key";
    secret_prompt_label: "貼上「{name}」的金鑰。金鑰不會顯示在畫面上。", "Paste the API key for “{name}”. It will not be shown.";
    key_entered: "已輸入：{summary}（{count} 字元）", "Entered: {summary} ({count} characters)";
    key_input_invalid: "金鑰只能包含英文字母、數字與符號，不能有空白。", "An API key contains only letters, digits and symbols, without spaces.";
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
    menu_platform_status: "平台狀態：{state}", "Platform status: {state}";
    platform_operational: "正常運作", "Operational";
    platform_degraded: "效能降低", "Degraded performance";
    platform_affected: "服務受影響", "Service disruption";
    menu_platform_announcements: "平台公告 ({count})", "Platform announcements ({count})";
    notice_platform_worse_title: "GPUtw 平台狀態：{state}", "GPUtw platform status: {state}";
    notice_platform_services: "受影響的服務：{services}", "Affected services: {services}";
    notice_platform_open: "按這則通知開啟狀態頁。", "Click this notification to open the status page.";
    notice_platform_recovered_title: "GPUtw 平台已恢復正常運作", "The GPUtw platform is operational again";
    notice_platform_recovered_body: "所有服務都已恢復正常運作。", "All services are operational again.";
    notice_platform_important_title: "GPUtw 重要公告 ({count})", "GPUtw important announcements ({count})";
    platform_list_separator: "、", ", ";
    skill_link_refused: "{path} 是符號連結或 junction。Skill 安裝不會經由連結寫入。", "{path} is a symbolic link or junction. Skill installation never writes through links.";
    skill_not_a_folder: "{path} 不是資料夾，無法在裡面放入 Skill 檔案。請移走或重新命名這個檔案後再試一次。", "{path} is not a folder, so Skill files cannot be placed in it. Move or rename that file, then try again.";
    skill_not_a_file: "{path} 是資料夾，不是檔案，所以 GPUtw MCP 不會更動它。請移走或重新命名這個資料夾後再試一次。", "{path} is a folder, not a file, so GPUtw MCP left it alone. Move or rename that folder, then try again.";
    skill_invalid_path: "{path} 不是有效的 Skill 檔案路徑，所以沒有讀取或寫入。", "{path} is not a valid Skill file path, so nothing was read or written there.";
    skill_folder_missing: "找不到資料夾：{path}", "Folder not found: {path}";
    skill_not_installed: "{path} 沒有由 GPUtw MCP 安裝的 Skill 副本。", "{path} has no Skill copy installed by GPUtw MCP.";
    skill_unmanaged: "{path} 已經存在，但裡面沒有 .gputw-skill.json，不是 GPUtw MCP 安裝的 Skill 副本，所以不會覆蓋。請先移走這個資料夾，或改裝到其他專案。", "{path} already exists without a .gputw-skill.json file, so it is not a Skill copy installed by GPUtw MCP and will not be overwritten. Move the folder away first, or install into another project.";
    skill_marker_invalid: "無法讀取 {path}，或它來自較新版本的 GPUtw MCP，所以這個 Skill 副本維持不變。", "Could not read {path}, or it comes from a newer GPUtw MCP, so this Skill copy was left unchanged.";
    skill_newer_copy: "{path} 的 Skill 副本來自較新的 GPUtw MCP 套件，這個套件的 Skill 比較舊，所以沒有變更。請改用較新的套件；若確定要換回這個版本，執行 gputw-mcp-cli skill update \"{path}\" --downgrade。", "The Skill copy in {path} comes from a newer GPUtw MCP package and this package has an older Skill, so it was left unchanged. Use the newer package, or run gputw-mcp-cli skill update \"{path}\" --downgrade to go back to this version.";
    skill_bundle_damaged: "套件內的 Skill 檔案遺失或已被修改：{path}。請重新解壓縮完整的 GPUtw-MCP 套件。", "A packaged Skill file is missing or modified: {path}. Extract the complete GPUtw-MCP package again.";
    skill_unknown_file: "{path} 不是這個專案中由 GPUtw MCP 管理的 Skill 檔案。請使用 skill status 列出的路徑。", "{path} is not a Skill file that GPUtw MCP manages in this project. Use a path listed by skill status.";
    skill_state_latest: "最新", "Up to date";
    skill_state_update: "可更新", "Update available";
    skill_state_changes: "有本地修改", "Local changes";
    skill_state_pinned: "已釘選", "Pinned";
    skill_state_newer: "比套件新", "Newer than package";
    skill_version_changes: "{version}（{count} 個檔案保留本地修改）", "{version} ({count} files keep local changes)";
    skill_version_change: "{version}（{count} 個檔案保留本地修改）", "{version} ({count} file keeps local changes)";
    skill_bundle_unavailable: "無法讀取套件內的 Skill：{error}。請確認 skill 資料夾和 gputw-mcp.exe 在同一個資料夾。", "Could not read the packaged Skill: {error}. Make sure the skill folder is next to gputw-mcp.exe.";
    cli_skill_installed: "已把 Skill {version} 安裝到 {dir}（{agents}）。", "Installed Skill {version} in {dir} ({agents}).";
    cli_skill_already: "{dir} 已有 Skill 副本，檔案沒有變更（{agents}）。要更新請執行 gputw-mcp-cli skill update。", "{dir} already has a Skill copy; no files changed ({agents}). Run gputw-mcp-cli skill update to update it.";
    cli_skill_updated: "已把 {path} 更新到 Skill {version}。", "Updated {path} to Skill {version}.";
    cli_skill_kept: "以下檔案有本地修改，已保留（加上 --force <檔案> 或 --force-all 才會覆蓋）：", "These files have local changes and were kept (add --force <file> or --force-all to overwrite them):";
    cli_skill_deleted: "以下檔案已在本機刪除，沒有放回（加上 --force <檔案> 可以放回）：", "These files were deleted locally and were not restored (add --force <file> to restore them):";
    cli_skill_skipped: "略過已釘選的專案：{path}", "Skipped pinned project: {path}";
    cli_skill_skipped_newer: "略過 {path}：它的 Skill 比這個套件新。請改用較新的 GPUtw MCP 套件。", "Skipped {path}: its Skill is newer than this package. Use a newer GPUtw MCP package.";
    cli_skill_failed: "無法更新 {path}：{error}", "Could not update {path}: {error}";
    cli_skill_updated_all: "已更新 {count} 個專案。", "Updated {count} projects.";
    cli_skill_no_projects: "還沒有安裝 Skill 的專案。執行 gputw-mcp-cli skill install <專案資料夾> 安裝。", "No project has the Skill yet. Run gputw-mcp-cli skill install <project-folder> to install it.";
    cli_skill_list_header: "專案資料夾 | 釘選", "Project folder | Pinned";
    cli_skill_status_header: "專案資料夾 | AI 工具 | 版本 | 狀態", "Project folder | AI tools | Version | Status";
    cli_skill_changed_line: "  本地修改：{path}", "  Local change: {path}";
    cli_skill_deleted_line: "  已刪除：{path}", "  Deleted: {path}";
    cli_skill_bundle: "套件內的 Skill：{version}（{commit}）", "Packaged Skill: {version} ({commit})";
    cli_skill_no_changes: "沒有本地修改。", "No local changes.";
    cli_skill_pinned: "已釘選 {path}。skill update --all 會略過它。", "Pinned {path}. skill update --all skips it.";
    cli_skill_unpinned: "已解除釘選 {path}。", "Unpinned {path}.";
    cli_bad_agents: "--agent 只接受 claude、codex、gemini，以逗號分隔。", "--agent accepts claude, codex and gemini, separated by commas.";
    cli_missing_project: "請指定專案資料夾。", "Specify a project folder.";
    cli_update_target: "請指定專案資料夾，或使用 --all。", "Specify a project folder or --all.";
    cli_force_conflict: "--force 與 --force-all 不能同時使用。", "Use either --force or --force-all, not both.";
    cli_force_with_all: "--all 只能搭配 --force-all。", "--all can only be combined with --force-all.";
    cli_downgrade_with_all: "--downgrade 只能用在單一專案，不能搭配 --all。", "--downgrade works on one project at a time, not with --all.";
    tab_skill: "Skill", "Skill";
    skill_intro: "把 GPUtw 官方 Skill 安裝到專案資料夾，讓 Claude Code、Codex 與 Gemini CLI 學會使用 GPUtw。更新時會保留你修改過的檔案。", "Install the official GPUtw Skill in a project folder so that Claude Code, Codex and Gemini CLI learn how to use GPUtw. Updates keep the files you have changed.";
    skill_column_project: "專案資料夾", "Project folder";
    skill_column_agents: "AI 工具", "AI tools";
    skill_column_version: "版本", "Version";
    button_skill_install: "安裝到資料夾…", "Install in folder…";
    button_skill_update: "更新", "Update";
    button_skill_update_all: "全部更新", "Update all";
    button_pin: "釘選", "Pin";
    button_unpin: "解除釘選", "Unpin";
    button_open_folder: "開啟資料夾", "Open folder";
    skill_pick_folder: "選擇要安裝 Skill 的專案資料夾", "Choose the project folder for the Skill";
    skill_pick_folder_failed: "無法取得所選資料夾的路徑。請選擇磁碟或網路共用上的一般資料夾。", "Could not get the path of the chosen folder. Choose a regular folder on a drive or network share.";
    skill_agents_title: "選擇 AI 工具", "Choose AI tools";
    skill_agents_label: "要為哪些 AI 工具安裝 Skill？Codex 與 Gemini CLI 共用 .agents\\skills\\gputw。", "Which AI tools should get the Skill? Codex and Gemini CLI share .agents\\skills\\gputw.";
    skill_agents_none: "請至少選擇一個 AI 工具。", "Choose at least one AI tool.";
    skill_installed_notice: "已把 Skill {version} 安裝到 {path}。", "Installed Skill {version} in {path}.";
    skill_already_notice: "{path} 已有 Skill 副本，檔案沒有變更。要更新請在清單中選取這個專案，再按「更新」。", "{path} already has a Skill copy; no files changed. To update it, select the project in the list and click Update.";
    skill_updated_notice: "已把 {path} 更新到 Skill {version}。", "Updated {path} to Skill {version}.";
    skill_kept_notice: "以下檔案有本地修改，已保留：\n{files}", "These files have local changes and were kept:\n{files}";
    skill_updated_all_notice: "已更新 {count} 個專案，略過 {skipped} 個已釘選的專案。", "Updated {count} projects and skipped {skipped} pinned projects.";
    skill_failed_notice: "無法更新 {path}：{error}", "Could not update {path}: {error}";
    skill_skipped_newer_notice: "略過 {path}：它的 Skill 比這個套件新。請改用較新的 GPUtw MCP 套件。", "Skipped {path}: its Skill is newer than this package. Use a newer GPUtw MCP package.";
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
            fill(
                "金鑰「{name}」剩 {days} 天，{name}",
                &[("name", "school"), ("days", "3")]
            ),
            "金鑰「school」剩 3 天，school"
        );
    }

    #[test]
    fn language_selects_the_table() {
        assert_eq!(for_lang(Lang::English).tray_connected, "MCP connected");
        assert_eq!(
            for_lang(Lang::TraditionalChinese).tray_connected,
            "MCP 已連線"
        );
    }
}
