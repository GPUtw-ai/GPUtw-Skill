# 第 2 期：平台狀態與平台公告 實作計畫

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 依設計規格第 4 節，讓擁有通知區圖示的行程定期讀取 GPUtw 的平台狀態與平台公告，在選單顯示「平台狀態」與「平台公告 (N)」，並在出現重要公告、平台狀態變差或恢復正常運作時跳出氣球通知。

**Architecture:** 新增 `tray/src/platform/` 模組。解析（`feed`）、`platform-status.json`（`memory`）、通知規則（`watch`）與文字組成（`present`）都是純邏輯，以 `StatusSource` trait 抽換 HTTP、以 `DataDir` 抽換資料夾，單元測試不碰網路與真實資料夾。`tray.rs` 只負責在背景執行緒輪詢、把結果交給 `Tracker`、畫選單與顯示氣球。只改動通知區行程，不碰 `session.rs` 的金鑰流程、CLI 或管理視窗。

**Tech Stack:** Rust 2021（工具鏈 1.91.0 MSVC）、`windows-sys` 0.61.2、`serde_json` 1。不新增 crate，也不新增 `windows-sys` feature（用到的 `AppendMenuW`、`CreatePopupMenu`、`DestroyMenu`、`MF_POPUP`、`SetTimer`、`KillTimer`、`NIIF_INFO`、`NIIF_WARNING` 都在既有的 `Win32_UI_WindowsAndMessaging` 與 `Win32_UI_Shell`，已對照 `windows-sys-0.61.2` 原始碼確認）。

## Global Constraints

- 本計畫從第 1 期計畫 `docs/superpowers/plans/2026-12-08-01-keys-foundation.md` 全部完成後的程式碼開始，直接使用它定義的介面，不改它們的簽章。
- 設計規格 `docs/superpowers/specs/2026-12-08-keys-status-skill-design.md` 的決定一律照做，不重新討論。用詞依 `GLOSSARY.md`：**平台狀態**（不用 Server 狀態、伺服器狀態、系統狀態）、**平台公告**（不用通知、事件；進行中為 active，結束後為 history）、**重要公告**、**連線狀態**、**金鑰**。
- Rust edition 2021；工具鏈 `1.91.0-x86_64-pc-windows-msvc`。
- 不新增任何 crate，不新增 `windows-sys` feature；`Cargo.toml` 與 `Cargo.lock` 都不變動（每個 cargo 指令都帶 `--locked`）。
- 每個任務結束前，以下三個指令都必須通過（從 repo 根目錄執行，讓 `.cargo/config.toml` 的 `+crt-static` 生效）：
  - `cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all -- --check`
  - `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml`
  - `cargo +1.91.0 clippy --locked --manifest-path tray/Cargo.toml --all-targets -- -D warnings`
- 文件與說明文字用台灣繁體中文；程式碼、識別字、指令用英文。介面字串全部加在 `tray/src/text.rs` 的 `texts!` 巨集（每行 `欄位名: "繁中", "English";`，兩種語言的 `{佔位符}` 必須相同）。
- 資料來源：`https://api.gputw.ai/api/config/status`（公告）與 `/api/config/status/uptime`（整體與元件狀態）。無公開文件，讀取或解析失敗時靜默略過。
- 只有擁有通知區圖示的行程輪詢：取得圖示時檢查一次，之後每 10 分鐘一次（第一次延後 20 秒、測試群組不輪詢，見「本計畫自行決定的細節」）。
- 狀態等級：`operational` < `degraded` < 其他任何值（服務受影響）。`nodata` 不參與比較。
- 通知規則：新出現的進行中公告每個 `id` 只處理一次；`important: true` 跳氣球通知，一般公告不跳通知、只計入選單；整體狀態等級變差時通知，恢復為 `operational` 時再通知一次；歷史公告不通知；第一次執行（沒有 `platform-status.json`）時，把當下所有進行中公告記為已處理，只對重要公告通知。
- 選單：「平台狀態：正常運作／效能降低／服務受影響」；「平台公告 (N)」子選單列出進行中公告標題。點擊任一項或點擊氣球通知，開啟對應語言的狀態頁（`/zh-TW/status`、`/ja/status`、`/en/status`）。
- 公告語言：Windows 顯示語言為繁中用中文、日文用日文，其他用英文（第 1 期的 `lang::content_lang()`）；挑到的語言欄位為空時改用英文，再改用中文。選單與通知的固定文字依介面語言（`text::t()`，繁中或英文）。
- 本機資料：`platform-status.json` 放在 `DataDir::user()`（`%LOCALAPPDATA%\GPUtw-MCP\`；測試群組不輪詢，所以不會寫入），以 `DataDir::write_json` 寫入暫存檔再改名。內容為已通知過的公告 `id` 與上一次的整體平台狀態。
- 安全規則：查詢主機在編譯時固定（`keys::probe::API_HOST`），只走 HTTPS，不跟隨轉址，一律透過第 1 期的 `http::get`（`WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION | WINHTTP_DISABLE_REDIRECTS`、逾時 5 秒、本文上限 1 MiB），而且不帶金鑰。網路來的文字在進入選單或氣球前，一律去除控制字元與雙向文字字元（第 1 期的 `connections::is_bidi_control`）。
- 每個任務最後一步是 commit，commit 訊息最後一行必須是：`Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`。
- 編寫程式時遵守 clippy 1.91 預設規則，常見陷阱：`format!` 參數要內嵌（`format!("{name}")`）、不要寫 `const X: &'static str`、`#[cfg(test)] mod tests` 必須在檔案最後、測試裡不要寫 `assert_eq!(x, true)`。

## 本計畫自行決定的細節

規格沒有寫到、由本計畫決定的部分，審查時請特別確認：

- **狀態頁主機**：`https://gputw.ai` 加上 `ContentLang::status_path()`，例如 `https://gputw.ai/zh-TW/status`。2026-12-08 實測 `gputw.ai` 與 `status.gputw.ai` 的三種路徑都回應 200；選 `gputw.ai`，與第 1 期「如何取得金鑰」連結同一個主機。
- **API 格式**（2026-12-08 實測）：兩個端點都回傳 `{"success": true, "data": …}`。公告在 `data.active[]` 與 `data.history[]`，欄位為 `id`、`titleZh/En/Ja`、`bodyZh/En/Ja`、`important`；狀態在 `data.overall.state` 與 `data.components[]`（`nameZh/En/Ja`、`state`）。`success` 不是 `true`、`data.active` 不是陣列、`data.overall.state` 不是字串時，整份文件視為讀取失敗。
- **第一次執行的狀態基準**：規格第 4 節說第一次執行「只對重要公告通知」，所以沒有上一次的整體平台狀態時（第一次執行，或之前每次都讀到 `nodata` 或讀取失敗），把這次讀到的狀態直接記為基準，不發出狀態變化的通知。第一次執行時平台已是 `degraded` 或更差，不跳氣球，只在選單顯示。
- **同時有多件事要通知**：Windows 一次只顯示一個氣球，所以合成一則：狀態變差或恢復時以狀態為標題，內文先寫受影響的服務（或恢復說明），再逐行列出新的重要公告標題；只有一則重要公告時顯示它自己的標題與內文；有多則時標題為「GPUtw 重要公告 (N)」，內文逐行列出標題。狀態變差的氣球用警告圖示，其餘用資訊圖示。
- **氣球沒顯示成功時**（例如檔案總管正在重啟）不記錄為已處理，下一次輪詢會再通知。第 1 期的 `Notification::show` 改成氣球顯示成功後才記下點擊動作，避免沒顯示的平台通知改掉畫面上另一則氣球（例如金鑰警告）的點擊動作。
- **與其他氣球錯開**：`balloon` 只記得最近一則氣球的點擊動作，而取得圖示時，官方更新檢查與第 1 期的金鑰通知（`WM_COPYDATA`）也可能同時跳出氣球。所以第一次輪詢在取得圖示 20 秒後才開始（規格「取得圖示時檢查一次」的小幅延後）；輪詢完成時若 20 秒內已顯示過其他氣球，這次的通知先不顯示、不記錄為已處理，20 秒後再輪詢一次。仍然存在的限制：平台通知顯示後才跳出的其他氣球會蓋掉它的點擊動作；從控制中心點擊較早的通知時，開啟的是最近一則氣球的目標。
- **選單**：平台區塊放在「管理…」與「檢查官方更新」之間，前後各有分隔線。還沒成功讀到狀態時不顯示「平台狀態」行；沒有進行中公告時不顯示「平台公告 (N)」。某一份文件讀取失敗時，選單保留上一次成功讀到的內容；狀態文件讀取成功但整體狀態為 `nodata` 時，不是讀取失敗，「平台狀態」行隱藏（不保留舊的等級）。公告標題在選單中最多 60 個字元（超過加「…」），`&` 顯示為字面。
- **已處理的公告 `id`** 最多保留 256 個，最新的在前；`platform-status.json` 帶 `"schemaVersion": 1`。只有「檔案不存在」，或檔案內容不是 JSON、版本不符、格式錯誤（下次儲存會覆寫）時視為第一次執行；檔案存在但這次讀不到（例如防毒或備份軟體暫時鎖住），這次輪詢只更新選單，不通知也不寫檔，下一次輪詢再讀。
- **測試群組不輪詢**：和官方更新檢查一樣，設定了 `GPUTW_MCP_INSTANCE` 時（`updates::automatic_checks_enabled()` 為 false）不自動輪詢，讓隔離的整合測試不連網、不跳氣球，也不在 `%LOCALAPPDATA%\GPUtw-MCP\<instance>\` 留下 `platform-status.json`。
- **整合測試**：規格第 8 節的 Python 整合測試範圍不含平台狀態，而且結果取決於 GPUtw 當下的公告，所以本期只加單元測試，Task 6 另有手動確認步驟。

---

## File Structure

| 路徑 | 狀態 | 責任 |
| --- | --- | --- |
| `tray/src/lib.rs` | 修改 | 加入 `pub mod platform;` |
| `tray/src/platform/mod.rs` | 新增 | `Level`、`View`、`Check`、`check()`、`Tracker`、輪詢間隔 |
| `tray/src/platform/feed.rs` | 新增 | 解析兩份 JSON：`Localized`、`Announcement`、`Component`、`Uptime` |
| `tray/src/platform/memory.rs` | 新增 | `platform-status.json`：已處理的公告 `id`、上一次的整體平台狀態 |
| `tray/src/platform/watch.rs` | 新增 | 通知規則：公告去重、第一次執行、狀態變差與恢復 |
| `tray/src/platform/present.rs` | 新增 | 選單文字、氣球通知內容、狀態頁網址、網路文字清理 |
| `tray/src/platform/source.rs` | 新增 | `StatusSource` trait、`GpuTwStatus`（WinHTTP）、測試用 `FakeSource` |
| `tray/src/text.rs` | 修改 | 平台狀態與平台公告的字串 |
| `tray/src/notice.rs` | 修改 | `NoticeAction::Status` |
| `tray/src/launch.rs` | 修改 | `act(NoticeAction::Status)` 開啟狀態頁 |
| `tray/src/tray.rs` | 修改 | 輪詢計時器與背景執行緒、選單的平台區塊、氣球點擊 |
| `README.md`、`README.zh-TW.md`、`README.ja.md`、`README.ko.md` | 修改 | 通知區表格與說明 |

---

### Task 1: 狀態等級與兩份狀態文件的解析

**Files:**
- Create: `tray/src/platform/mod.rs`, `tray/src/platform/feed.rs`
- Modify: `tray/src/lib.rs`

**Interfaces:**
- Consumes: `gputw_mcp::lang::ContentLang { Chinese, Japanese, English }`（第 1 期 Task 3）。
- Produces:
  - `gputw_mcp::platform::Level { Operational, Degraded, Affected }`（`Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord`，後面的較差）：`Level::from_state(state: &str) -> Option<Level>`（`""` 與 `"nodata"` 為 `None`）、`Level::as_str(self) -> &'static str`（`"operational"`、`"degraded"`、`"affected"`）。
  - `gputw_mcp::platform::feed::ANNOUNCEMENTS_PATH: &str = "/api/config/status"`、`feed::UPTIME_PATH: &str = "/api/config/status/uptime"`。
  - `feed::Localized { pub zh: String, pub en: String, pub ja: String }`（`Clone, Debug, Default, PartialEq, Eq`）：`pick(&self, lang: ContentLang) -> &str`。
  - `feed::Announcement { pub id: String, pub title: Localized, pub body: Localized, pub important: bool }`（`Clone, Debug, PartialEq, Eq`）。
  - `feed::Component { pub name: Localized, pub level: Option<Level> }`、`feed::Uptime { pub overall: Option<Level>, pub components: Vec<Component> }`（皆 `Clone, Debug, PartialEq, Eq`）。
  - `feed::announcements(document: &Value) -> Option<Vec<Announcement>>`（只讀 `data.active`）、`feed::uptime(document: &Value) -> Option<Uptime>`。

- [ ] **Step 1: 寫測試與空實作**

在 `tray/src/lib.rs` 依字母順序加入 `pub mod platform;`。

建立 `tray/src/platform/mod.rs`：

```rust
//! GPUtw platform status and platform announcements. Only the process that owns the tray
//! icon polls them.

pub mod feed;

/// How well the GPUtw platform is running. Later variants are worse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Operational,
    Degraded,
    /// Any state other than `operational`, `degraded` and `nodata`.
    Affected,
}

impl Level {
    /// `nodata` (and an empty state) takes no part in comparisons.
    pub fn from_state(state: &str) -> Option<Level> {
        let _ = state;
        None
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Level::Operational => "operational",
            Level::Degraded => "degraded",
            Level::Affected => "affected",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_order_operational_then_degraded_then_everything_else() {
        assert!(Level::Operational < Level::Degraded);
        assert!(Level::Degraded < Level::Affected);
        assert_eq!(Level::from_state("operational"), Some(Level::Operational));
        assert_eq!(Level::from_state("degraded"), Some(Level::Degraded));
        for state in ["outage", "major_outage", "maintenance", "Operational"] {
            assert_eq!(Level::from_state(state), Some(Level::Affected), "{state}");
        }
    }

    #[test]
    fn nodata_takes_no_part_in_comparisons() {
        assert_eq!(Level::from_state("nodata"), None);
        assert_eq!(Level::from_state(""), None);
    }

    #[test]
    fn stored_names_read_back_as_the_same_level() {
        for level in [Level::Operational, Level::Degraded, Level::Affected] {
            assert_eq!(Level::from_state(level.as_str()), Some(level));
        }
    }
}
```

建立 `tray/src/platform/feed.rs`：

```rust
//! Reads `/api/config/status` (platform announcements) and `/api/config/status/uptime`
//! (platform status). GPUtw publishes no documentation for either, so anything unexpected
//! reads as `None` and the caller skips it without telling the user.

use super::Level;
use crate::lang::ContentLang;
use serde_json::Value;

pub const ANNOUNCEMENTS_PATH: &str = "/api/config/status";
pub const UPTIME_PATH: &str = "/api/config/status/uptime";
/// Caps what one response can make the tray keep.
const MAX_ITEMS: usize = 50;
const MAX_ID: usize = 128;

/// Text that GPUtw publishes in Chinese, English and Japanese.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Localized {
    pub zh: String,
    pub en: String,
    pub ja: String,
}

impl Localized {
    /// Reads `<field>Zh`, `<field>En` and `<field>Ja`; a missing or non-string value is empty.
    fn read(object: &Value, field: &str) -> Self {
        let text = |suffix: &str| {
            let name = format!("{field}{suffix}");
            object[name.as_str()]
                .as_str()
                .unwrap_or_default()
                .to_owned()
        };
        Self {
            zh: text("Zh"),
            en: text("En"),
            ja: text("Ja"),
        }
    }

    /// The text for `lang`. An empty field falls back to English, then to Chinese.
    pub fn pick(&self, lang: ContentLang) -> &str {
        let _ = lang;
        ""
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Announcement {
    pub id: String,
    pub title: Localized,
    pub body: Localized,
    pub important: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Component {
    pub name: Localized,
    pub level: Option<Level>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Uptime {
    /// `None` when the overall state is `nodata`.
    pub overall: Option<Level>,
    pub components: Vec<Component>,
}

/// Active announcements only. History is never notified, so it is not read.
pub fn announcements(document: &Value) -> Option<Vec<Announcement>> {
    let _ = (document, MAX_ITEMS, MAX_ID);
    None
}

pub fn uptime(document: &Value) -> Option<Uptime> {
    let _ = document;
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn status_document() -> Value {
        json!({
            "success": true,
            "data": {
                "active": [
                    {
                        "id": "a1",
                        "titleZh": "維護公告",
                        "titleEn": "Maintenance",
                        "titleJa": "メンテナンス",
                        "bodyZh": "今晚維護",
                        "bodyEn": "Tonight",
                        "bodyJa": "",
                        "important": true,
                        "startsAt": "2026-12-06T11:38:38.260Z",
                        "endsAt": null
                    },
                    {
                        "id": "a2",
                        "titleZh": "新機型",
                        "titleEn": "New GPUs",
                        "titleJa": null,
                        "bodyEn": "Soon",
                        "important": false
                    },
                    { "titleEn": "No id", "important": true },
                    { "id": "a3", "titleZh": "", "titleEn": " ", "important": true },
                    { "id": "x".repeat(129), "titleEn": "Long id" },
                    { "id": "a4", "titleEn": "Flag is text", "important": "true" }
                ],
                "history": [
                    { "id": "h1", "titleEn": "Old incident", "important": true }
                ]
            },
            "error": null
        })
    }

    fn uptime_document(overall: &str) -> Value {
        json!({
            "success": true,
            "data": {
                "generatedAt": "2026-12-08T05:39:56.791Z",
                "overall": { "state": overall, "uptimePct": 99.98 },
                "components": [
                    {
                        "key": "gpu_instances",
                        "nameZh": "GPU 執行個體",
                        "nameEn": "GPU instances",
                        "nameJa": "GPU インスタンス",
                        "state": "operational"
                    },
                    {
                        "key": "ssh",
                        "nameZh": "SSH 連線",
                        "nameEn": "SSH access",
                        "nameJa": "",
                        "state": "major_outage"
                    },
                    { "key": "vault", "nameEn": "Vault storage", "state": "nodata" }
                ]
            }
        })
    }

    #[test]
    fn active_announcements_are_read_and_history_is_ignored() {
        let list = announcements(&status_document()).unwrap();
        let ids: Vec<&str> = list.iter().map(|item| item.id.as_str()).collect();
        assert_eq!(ids, ["a1", "a2", "a4"]);
        assert!(list[0].important);
        assert!(!list[1].important);
        assert!(!list[2].important);
    }

    #[test]
    fn text_follows_the_language_then_english_then_chinese() {
        let list = announcements(&status_document()).unwrap();
        assert_eq!(list[0].title.pick(ContentLang::Japanese), "メンテナンス");
        assert_eq!(list[0].title.pick(ContentLang::Chinese), "維護公告");
        assert_eq!(list[0].body.pick(ContentLang::Japanese), "Tonight");
        assert_eq!(list[1].title.pick(ContentLang::Japanese), "New GPUs");
        let chinese_only = Localized {
            zh: "只有中文".into(),
            en: " ".into(),
            ja: String::new(),
        };
        assert_eq!(chinese_only.pick(ContentLang::English), "只有中文");
        assert_eq!(chinese_only.pick(ContentLang::Japanese), "只有中文");
        assert_eq!(Localized::default().pick(ContentLang::Chinese), "");
    }

    #[test]
    fn unexpected_status_documents_read_as_missing() {
        for document in [
            json!({ "success": false, "data": { "active": [] } }),
            json!({ "success": true, "data": {} }),
            json!({ "success": true, "data": { "active": "none" } }),
            json!([]),
            json!("text"),
        ] {
            assert_eq!(announcements(&document), None, "{document}");
        }
        let empty = json!({ "success": true, "data": { "active": [] } });
        assert_eq!(announcements(&empty), Some(Vec::new()));
    }

    #[test]
    fn active_announcements_are_capped() {
        let items: Vec<Value> = (0..80)
            .map(|n| json!({ "id": format!("id-{n}"), "titleEn": "Title" }))
            .collect();
        let document = json!({ "success": true, "data": { "active": items } });
        assert_eq!(announcements(&document).unwrap().len(), 50);
    }

    #[test]
    fn uptime_reads_overall_and_component_levels() {
        let uptime = uptime(&uptime_document("degraded")).unwrap();
        assert_eq!(uptime.overall, Some(Level::Degraded));
        let levels: Vec<Option<Level>> = uptime.components.iter().map(|item| item.level).collect();
        assert_eq!(
            levels,
            [Some(Level::Operational), Some(Level::Affected), None]
        );
        assert_eq!(uptime.components[1].name.pick(ContentLang::Japanese), "SSH access");
        assert_eq!(uptime.components[0].name.pick(ContentLang::Chinese), "GPU 執行個體");
    }

    #[test]
    fn nodata_overall_is_read_but_takes_no_part() {
        assert_eq!(uptime(&uptime_document("nodata")).unwrap().overall, None);
    }

    #[test]
    fn unexpected_uptime_documents_read_as_missing() {
        for document in [
            json!({ "success": false, "data": { "overall": { "state": "operational" } } }),
            json!({ "success": true, "data": { "overall": {} } }),
            json!({ "success": true, "data": { "overall": { "state": 1 } } }),
            json!(null),
        ] {
            assert_eq!(uptime(&document), None, "{document}");
        }
        let bare = json!({ "success": true, "data": { "overall": { "state": "operational" } } });
        assert_eq!(
            uptime(&bare),
            Some(Uptime {
                overall: Some(Level::Operational),
                components: Vec::new()
            })
        );
    }
}
```

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml platform`
Expected: `levels_order_operational_then_degraded_then_everything_else`、`stored_names_read_back_as_the_same_level`、`active_announcements_are_read_and_history_is_ignored`、`text_follows_the_language_then_english_then_chinese`、`uptime_reads_overall_and_component_levels` 等 FAIL（`nodata_takes_no_part_in_comparisons` 與部分「讀成 `None`」的測試會因空實作而碰巧通過）。編譯時的 dead_code 警告在 Step 3 後消失。

- [ ] **Step 3: 實作**

在 `tray/src/platform/mod.rs` 把 `Level::from_state` 換成：

```rust
    pub fn from_state(state: &str) -> Option<Level> {
        match state {
            "" | "nodata" => None,
            "operational" => Some(Level::Operational),
            "degraded" => Some(Level::Degraded),
            _ => Some(Level::Affected),
        }
    }
```

在 `tray/src/platform/feed.rs` 把 `Localized::pick`、`announcements`、`uptime` 換成以下內容，並在 `uptime` 之後加入三個私有函式：

```rust
    pub fn pick(&self, lang: ContentLang) -> &str {
        let preferred = match lang {
            ContentLang::Chinese => &self.zh,
            ContentLang::Japanese => &self.ja,
            ContentLang::English => &self.en,
        };
        [preferred, &self.en, &self.zh]
            .into_iter()
            .find(|text| !text.trim().is_empty())
            .map_or("", String::as_str)
    }
```

```rust
pub fn announcements(document: &Value) -> Option<Vec<Announcement>> {
    let active = data(document)?["active"].as_array()?;
    Some(
        active
            .iter()
            .filter_map(announcement)
            .take(MAX_ITEMS)
            .collect(),
    )
}

pub fn uptime(document: &Value) -> Option<Uptime> {
    let data = data(document)?;
    let overall = data["overall"]["state"].as_str()?;
    let components = data["components"]
        .as_array()
        .map(|list| list.iter().take(MAX_ITEMS).map(component).collect())
        .unwrap_or_default();
    Some(Uptime {
        overall: Level::from_state(overall),
        components,
    })
}

fn data(document: &Value) -> Option<&Value> {
    if document["success"].as_bool() == Some(true) {
        Some(&document["data"])
    } else {
        None
    }
}

/// Skips entries without a usable id or without a title in any language.
fn announcement(item: &Value) -> Option<Announcement> {
    let id = item["id"]
        .as_str()
        .filter(|id| !id.is_empty() && id.len() <= MAX_ID)?;
    let title = Localized::read(item, "title");
    if title.pick(ContentLang::English).is_empty() {
        return None;
    }
    Some(Announcement {
        id: id.to_owned(),
        title,
        body: Localized::read(item, "body"),
        important: item["important"].as_bool() == Some(true),
    })
}

fn component(item: &Value) -> Component {
    Component {
        name: Localized::read(item, "name"),
        level: item["state"].as_str().and_then(Level::from_state),
    }
}
```

- [ ] **Step 4: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml platform`
Expected: `platform` 的 10 個測試 PASS。

- [ ] **Step 5: 檢查並 commit**

```powershell
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all -- --check
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml
cargo +1.91.0 clippy --locked --manifest-path tray/Cargo.toml --all-targets -- -D warnings
git add tray/src/lib.rs tray/src/platform/mod.rs tray/src/platform/feed.rs
git commit -m "Read GPUtw platform status and announcement documents" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

Expected：fmt 檢查無差異；全部測試 PASS；clippy 無警告。

---

### Task 2: `platform-status.json`

**Files:**
- Create: `tray/src/platform/memory.rs`
- Modify: `tray/src/platform/mod.rs`

**Interfaces:**
- Consumes: `platform::Level`（Task 1）；`gputw_mcp::data::DataDir`（`write_json(&self, file: &str, value: &Value) -> io::Result<()>`、`root(&self) -> &Path`）與測試專用 `data::TestDir`（`create() -> TestDir`、欄位 `pub dir: DataDir`），皆來自第 1 期 Task 5。不用 `DataDir::read_json`：它把「檔案不存在」與「暫時讀不到」都回傳 `None`，這裡必須分開。
- Produces:
  - `gputw_mcp::platform::memory::FILE: &str = "platform-status.json"`、`memory::SCHEMA_VERSION: u64 = 1`、`memory::MAX_SEEN: usize = 256`。
  - `memory::Memory { pub seen: Vec<String>, pub overall: Option<Level> }`（`Clone, Debug, Default, PartialEq, Eq`；`seen` 最新的在前）：`from_json(value: &Value) -> Option<Memory>`、`to_json(&self) -> Value`、`load(dir: &DataDir) -> Stored`、`save(&self, dir: &DataDir) -> io::Result<()>`。
  - `memory::Stored { Missing, Found(Memory), Unreadable }`（`Clone, Debug, PartialEq, Eq`）：`Missing` 是檔案不存在，或內容不是 JSON、版本不符、格式錯誤，代表第一次執行；`Unreadable` 是檔案存在但這次開不了或讀不完（例如被其他程式鎖住）。

- [ ] **Step 1: 寫測試與空實作**

在 `tray/src/platform/mod.rs` 的 `pub mod feed;` 下一行加入 `pub mod memory;`。

建立 `tray/src/platform/memory.rs`：

```rust
//! `platform-status.json`: the announcements already handled and the last platform status.

use super::Level;
use crate::data::DataDir;
use serde_json::{json, Value};
use std::fs;
use std::io::{self, Read};

pub const FILE: &str = "platform-status.json";
pub const SCHEMA_VERSION: u64 = 1;
/// Announcement ids kept, newest first.
pub const MAX_SEEN: usize = 256;
/// 256 ids of at most 128 bytes fit well within this.
const MAX_FILE: u64 = 65_536;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Memory {
    /// Ids of announcements already handled, newest first.
    pub seen: Vec<String>,
    /// The last overall platform status that took part in a comparison.
    pub overall: Option<Level>,
}

/// What `Memory::load` found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stored {
    /// No file, or one this version cannot use. This is the first run, and the next save
    /// replaces the file.
    Missing,
    Found(Memory),
    /// The file exists but could not be read this time, for example while another program
    /// holds it open. Treating this as a first run would notify old announcements again.
    Unreadable,
}

impl Memory {
    pub fn from_json(value: &Value) -> Option<Memory> {
        let _ = value;
        None
    }

    pub fn to_json(&self) -> Value {
        let _ = (SCHEMA_VERSION, MAX_SEEN);
        Value::Null
    }

    /// Only a missing or unusable file is a first run; a passing read failure is not.
    pub fn load(dir: &DataDir) -> Stored {
        let mut bytes = Vec::new();
        let read = fs::File::open(dir.root().join(FILE))
            .and_then(|file| file.take(MAX_FILE + 1).read_to_end(&mut bytes));
        match read {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Stored::Missing,
            Err(_) => Stored::Unreadable,
            Ok(_) if bytes.len() as u64 > MAX_FILE => Stored::Missing,
            Ok(_) => serde_json::from_slice::<Value>(&bytes)
                .ok()
                .as_ref()
                .and_then(Memory::from_json)
                .map_or(Stored::Missing, Stored::Found),
        }
    }

    pub fn save(&self, dir: &DataDir) -> io::Result<()> {
        dir.write_json(FILE, &self.to_json())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::TestDir;
    use std::os::windows::fs::OpenOptionsExt;

    #[test]
    fn memory_round_trips_through_the_data_folder() {
        let test = TestDir::create();
        assert_eq!(Memory::load(&test.dir), Stored::Missing);
        let memory = Memory {
            seen: vec!["a2".into(), "a1".into()],
            overall: Some(Level::Degraded),
        };
        memory.save(&test.dir).unwrap();
        assert!(test.dir.root().join(FILE).is_file());
        assert_eq!(Memory::load(&test.dir), Stored::Found(memory));
    }

    #[test]
    fn a_file_another_program_holds_open_is_not_a_first_run() {
        let test = TestDir::create();
        let memory = Memory {
            seen: vec!["a1".into()],
            overall: Some(Level::Operational),
        };
        memory.save(&test.dir).unwrap();
        // No sharing, like antivirus or backup software reading the file.
        let held = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(test.dir.root().join(FILE))
            .unwrap();
        assert_eq!(Memory::load(&test.dir), Stored::Unreadable);
        drop(held);
        assert_eq!(Memory::load(&test.dir), Stored::Found(memory));
    }

    #[test]
    fn a_damaged_file_is_a_first_run() {
        let test = TestDir::create();
        fs::create_dir_all(test.dir.root()).unwrap();
        fs::write(test.dir.root().join(FILE), b"{ not json").unwrap();
        assert_eq!(Memory::load(&test.dir), Stored::Missing);
        fs::write(test.dir.root().join(FILE), br#"{"schemaVersion":2,"seen":[]}"#).unwrap();
        assert_eq!(Memory::load(&test.dir), Stored::Missing);
    }

    #[test]
    fn the_file_carries_its_schema_version() {
        let value = Memory::default().to_json();
        assert_eq!(value, json!({ "schemaVersion": 1, "seen": [], "overall": null }));
    }

    #[test]
    fn unknown_versions_and_shapes_read_as_a_first_run() {
        for value in [
            json!({ "schemaVersion": 2, "seen": [], "overall": null }),
            json!({ "seen": [], "overall": null }),
            json!({ "schemaVersion": 1, "seen": "a1" }),
            json!({ "schemaVersion": 1 }),
            json!([]),
        ] {
            assert_eq!(Memory::from_json(&value), None, "{value}");
        }
    }

    #[test]
    fn stored_values_are_cleaned_and_capped() {
        let memory = Memory::from_json(&json!({
            "schemaVersion": 1,
            "seen": ["a", 3, "", null, "b"],
            "overall": "degraded"
        }))
        .unwrap();
        assert_eq!(memory.seen, ["a", "b"]);
        assert_eq!(memory.overall, Some(Level::Degraded));

        let ids: Vec<Value> = (0..300).map(|n| json!(format!("id-{n}"))).collect();
        let memory = Memory::from_json(&json!({
            "schemaVersion": 1,
            "seen": ids,
            "overall": "nodata"
        }))
        .unwrap();
        assert_eq!(memory.seen.len(), MAX_SEEN);
        assert_eq!(memory.seen[0], "id-0");
        assert_eq!(memory.overall, None);
    }
}
```

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml platform::memory`
Expected: `memory_round_trips_through_the_data_folder`、`a_file_another_program_holds_open_is_not_a_first_run`、`the_file_carries_its_schema_version`、`stored_values_are_cleaned_and_capped` FAIL（`a_damaged_file_is_a_first_run` 與 `unknown_versions_and_shapes_read_as_a_first_run` 會因空實作而碰巧通過）。

- [ ] **Step 3: 實作**

在 `tray/src/platform/memory.rs` 把 `from_json`、`to_json` 換成：

```rust
    pub fn from_json(value: &Value) -> Option<Memory> {
        if value["schemaVersion"].as_u64() != Some(SCHEMA_VERSION) {
            return None;
        }
        let seen = value["seen"]
            .as_array()?
            .iter()
            .filter_map(Value::as_str)
            .filter(|id| !id.is_empty())
            .take(MAX_SEEN)
            .map(str::to_owned)
            .collect();
        Some(Memory {
            seen,
            overall: value["overall"].as_str().and_then(Level::from_state),
        })
    }

    pub fn to_json(&self) -> Value {
        json!({
            "schemaVersion": SCHEMA_VERSION,
            "seen": self.seen,
            "overall": self.overall.map(Level::as_str),
        })
    }
```

- [ ] **Step 4: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml platform::memory`
Expected: 6 個測試 PASS。

- [ ] **Step 5: 檢查並 commit**

```powershell
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all -- --check
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml
cargo +1.91.0 clippy --locked --manifest-path tray/Cargo.toml --all-targets -- -D warnings
git add tray/src/platform/mod.rs tray/src/platform/memory.rs
git commit -m "Remember handled platform announcements and the last platform status" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

Expected：全部通過。

---

### Task 3: 通知規則（公告去重、第一次執行、狀態變差與恢復）

**Files:**
- Create: `tray/src/platform/watch.rs`
- Modify: `tray/src/platform/mod.rs`

**Interfaces:**
- Consumes: `platform::Level`、`feed::{Announcement, Localized, Uptime}`（Task 1）；`memory::{Memory, MAX_SEEN}`（Task 2）。
- Produces:
  - `gputw_mcp::platform::watch::Snapshot { pub announcements: Option<Vec<Announcement>>, pub uptime: Option<Uptime> }`（`Clone, Debug, Default, PartialEq, Eq`；`None` 表示那份文件讀取或解析失敗）。
  - `watch::Change { Worse(Level), Recovered }`（`Clone, Copy, Debug, PartialEq, Eq`）。
  - `watch::Outcome { pub memory: Memory, pub important: Vec<Announcement>, pub change: Option<Change> }`（`Clone, Debug, PartialEq, Eq`；`important` 是這次要通知的新重要公告，依 API 順序）。
  - `watch::evaluate(previous: Option<&Memory>, snapshot: &Snapshot) -> Outcome`（`previous` 為 `None` 表示第一次執行）。

- [ ] **Step 1: 寫測試與空實作**

在 `tray/src/platform/mod.rs` 的 `pub mod memory;` 下一行加入 `pub mod watch;`。

建立 `tray/src/platform/watch.rs`：

```rust
//! Decides what to notify. Pure: the caller fetches the documents, shows the notice and
//! saves the memory.

use super::feed::{Announcement, Uptime};
use super::memory::{Memory, MAX_SEEN};
use super::Level;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// `None` when `/api/config/status` could not be read.
    pub announcements: Option<Vec<Announcement>>,
    /// `None` when `/api/config/status/uptime` could not be read.
    pub uptime: Option<Uptime>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// The overall platform status got worse.
    Worse(Level),
    /// The overall platform status is `operational` again.
    Recovered,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// What to save once the notice has been shown.
    pub memory: Memory,
    /// New important announcements, in the order GPUtw lists them.
    pub important: Vec<Announcement>,
    pub change: Option<Change>,
}

/// Every active announcement is handled once. Only important ones are notified; the others
/// only appear in the menu. On the first run (`previous` is `None`) this records every active
/// announcement as handled and notifies the important ones. With no earlier platform status
/// (the first run, or only `nodata` so far), the status read now becomes the baseline and is
/// not notified. A document that could not be read changes nothing.
pub fn evaluate(previous: Option<&Memory>, snapshot: &Snapshot) -> Outcome {
    let _ = (snapshot, MAX_SEEN, Level::Operational);
    Outcome {
        memory: previous.cloned().unwrap_or_default(),
        important: Vec::new(),
        change: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::feed::Localized;

    fn item(id: &str, important: bool) -> Announcement {
        Announcement {
            id: id.to_owned(),
            title: Localized {
                zh: format!("公告 {id}"),
                en: format!("Notice {id}"),
                ja: String::new(),
            },
            body: Localized::default(),
            important,
        }
    }

    fn snapshot(items: Vec<Announcement>, overall: Option<Level>) -> Snapshot {
        Snapshot {
            announcements: Some(items),
            uptime: Some(Uptime {
                overall,
                components: Vec::new(),
            }),
        }
    }

    fn ids(list: &[Announcement]) -> Vec<&str> {
        list.iter().map(|item| item.id.as_str()).collect()
    }

    fn memory(seen: &[&str], overall: Option<Level>) -> Memory {
        Memory {
            seen: seen.iter().map(|id| (*id).to_owned()).collect(),
            overall,
        }
    }

    #[test]
    fn first_run_records_every_active_announcement_and_notifies_only_important_ones() {
        let outcome = evaluate(
            None,
            &snapshot(
                vec![item("a1", false), item("a2", true), item("a3", false)],
                Some(Level::Operational),
            ),
        );
        assert_eq!(ids(&outcome.important), ["a2"]);
        assert_eq!(outcome.memory.seen, ["a1", "a2", "a3"]);
        assert_eq!(outcome.change, None);
    }

    #[test]
    fn each_announcement_is_handled_once() {
        let first = evaluate(None, &snapshot(vec![item("a1", true)], None));
        assert_eq!(ids(&first.important), ["a1"]);
        let second = evaluate(
            Some(&first.memory),
            &snapshot(vec![item("a2", true), item("a1", true)], None),
        );
        assert_eq!(ids(&second.important), ["a2"]);
        assert_eq!(second.memory.seen, ["a2", "a1"]);
        let third = evaluate(Some(&second.memory), &snapshot(vec![item("a2", true)], None));
        assert!(third.important.is_empty());
    }

    #[test]
    fn ordinary_announcements_are_never_notified() {
        let outcome = evaluate(
            Some(&Memory::default()),
            &snapshot(vec![item("a1", false), item("a2", false)], None),
        );
        assert!(outcome.important.is_empty());
        assert_eq!(outcome.memory.seen, ["a1", "a2"]);
    }

    #[test]
    fn duplicate_ids_in_one_response_count_once() {
        let outcome = evaluate(None, &snapshot(vec![item("a1", true), item("a1", true)], None));
        assert_eq!(ids(&outcome.important), ["a1"]);
        assert_eq!(outcome.memory.seen, ["a1"]);
    }

    #[test]
    fn ended_announcements_stay_handled_newest_first_up_to_the_cap() {
        let old: Vec<String> = (0..MAX_SEEN).map(|n| format!("old-{n}")).collect();
        let previous = Memory {
            seen: old,
            overall: None,
        };
        let outcome = evaluate(Some(&previous), &snapshot(vec![item("new", false)], None));
        assert_eq!(outcome.memory.seen.len(), MAX_SEEN);
        assert_eq!(outcome.memory.seen[0], "new");
        assert_eq!(outcome.memory.seen[1], "old-0");
        assert!(!outcome.memory.seen.contains(&format!("old-{}", MAX_SEEN - 1)));
    }

    #[test]
    fn unreadable_documents_change_nothing() {
        let previous = memory(&["a1"], Some(Level::Degraded));
        let outcome = evaluate(Some(&previous), &Snapshot::default());
        assert_eq!(outcome.memory, previous);
        assert!(outcome.important.is_empty());
        assert_eq!(outcome.change, None);
    }

    #[test]
    fn a_worse_status_notifies_and_recovery_notifies_once() {
        let steps = [
            (Level::Degraded, Some(Change::Worse(Level::Degraded))),
            (Level::Affected, Some(Change::Worse(Level::Affected))),
            (Level::Degraded, None),
            (Level::Operational, Some(Change::Recovered)),
            (Level::Operational, None),
        ];
        let mut previous = memory(&[], Some(Level::Operational));
        for (level, expected) in steps {
            let outcome = evaluate(Some(&previous), &snapshot(Vec::new(), Some(level)));
            assert_eq!(outcome.change, expected, "{level:?}");
            assert_eq!(outcome.memory.overall, Some(level));
            previous = outcome.memory;
        }
    }

    #[test]
    fn nodata_keeps_the_last_status() {
        let previous = memory(&[], Some(Level::Degraded));
        let outcome = evaluate(Some(&previous), &snapshot(Vec::new(), None));
        assert_eq!(outcome.change, None);
        assert_eq!(outcome.memory.overall, Some(Level::Degraded));
        let recovered = evaluate(
            Some(&outcome.memory),
            &snapshot(Vec::new(), Some(Level::Operational)),
        );
        assert_eq!(recovered.change, Some(Change::Recovered));
    }

    #[test]
    fn the_first_known_status_is_the_baseline() {
        let calm = evaluate(None, &snapshot(Vec::new(), Some(Level::Operational)));
        assert_eq!(calm.change, None);
        let degraded = evaluate(None, &snapshot(Vec::new(), Some(Level::Degraded)));
        assert_eq!(degraded.change, None);
        assert_eq!(degraded.memory.overall, Some(Level::Degraded));
        let after_nodata = evaluate(
            Some(&memory(&["a1"], None)),
            &snapshot(Vec::new(), Some(Level::Affected)),
        );
        assert_eq!(after_nodata.change, None);
        assert_eq!(after_nodata.memory.overall, Some(Level::Affected));
        let recovered = evaluate(
            Some(&degraded.memory),
            &snapshot(Vec::new(), Some(Level::Operational)),
        );
        assert_eq!(recovered.change, Some(Change::Recovered));
    }
}
```

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml platform::watch`
Expected: `first_run_records_every_active_announcement_and_notifies_only_important_ones`、`each_announcement_is_handled_once`、`a_worse_status_notifies_and_recovery_notifies_once` 等 FAIL（`unreadable_documents_change_nothing` 會因空實作而碰巧通過）。`the_first_known_status_is_the_baseline` 在最後一段 `Recovered` 的斷言 FAIL。

- [ ] **Step 3: 實作**

在 `tray/src/platform/watch.rs` 把 `evaluate` 換成：

```rust
pub fn evaluate(previous: Option<&Memory>, snapshot: &Snapshot) -> Outcome {
    let before = previous.cloned().unwrap_or_default();
    let mut memory = before.clone();
    let mut important = Vec::new();
    if let Some(active) = &snapshot.announcements {
        let mut seen: Vec<String> = Vec::new();
        for announcement in active {
            if seen.contains(&announcement.id) {
                continue;
            }
            if announcement.important && !before.seen.contains(&announcement.id) {
                important.push(announcement.clone());
            }
            seen.push(announcement.id.clone());
        }
        for id in &before.seen {
            if !seen.contains(id) {
                seen.push(id.clone());
            }
        }
        seen.truncate(MAX_SEEN);
        memory.seen = seen;
    }
    let mut change = None;
    if let Some(current) = snapshot.uptime.as_ref().and_then(|uptime| uptime.overall) {
        // Without an earlier status, the current one is the baseline and is not notified.
        change = match before.overall {
            None => None,
            Some(last) if current > last => Some(Change::Worse(current)),
            Some(last) if current == Level::Operational && last != Level::Operational => {
                Some(Change::Recovered)
            }
            Some(_) => None,
        };
        memory.overall = Some(current);
    }
    Outcome {
        memory,
        important,
        change,
    }
}
```

- [ ] **Step 4: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml platform::watch`
Expected: 9 個測試 PASS。

- [ ] **Step 5: 檢查並 commit**

```powershell
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all -- --check
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml
cargo +1.91.0 clippy --locked --manifest-path tray/Cargo.toml --all-targets -- -D warnings
git add tray/src/platform/mod.rs tray/src/platform/watch.rs
git commit -m "Decide which platform announcements and status changes to notify" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

Expected：全部通過。

---

### Task 4: 選單文字、氣球通知內容與狀態頁

**Files:**
- Create: `tray/src/platform/present.rs`
- Modify: `tray/src/platform/mod.rs`, `tray/src/text.rs`, `tray/src/notice.rs`, `tray/src/launch.rs`

**Interfaces:**
- Consumes:
  - `platform::Level`、`feed::{Announcement, Component, Localized, Uptime}`（Task 1）；`memory::Memory`（Task 2）；`watch::{Change, Outcome}`（Task 3）。
  - 第 1 期：`lang::ContentLang`、`ContentLang::status_path(self) -> &'static str`、`lang::content_lang() -> ContentLang`（Task 3）；`text::{Text, fill, EN, ZH}`（Task 3）；`connections::is_bidi_control(c: char) -> bool`（Task 13）；`notice::{Notice, NoticeAction}`（`Notice { pub title: String, pub body: String, pub action: NoticeAction, pub warning: bool }`）與 `launch::{open_url, open_manager, act}`（Task 14）；`updates::RELEASE_URL`。
- Produces:
  - `gputw_mcp::notice::NoticeAction::Status`（編碼值 3）；`launch::act(NoticeAction::Status)` 以 `open_url` 開啟 `present::status_url(lang::content_lang())`。
  - `gputw_mcp::platform::present::STATUS_SITE: &str = "https://gputw.ai"`、`status_url(lang: ContentLang) -> String`。
  - `present::level_label(level: Level, text: &Text) -> &'static str`、`status_line(level: Level, text: &Text) -> String`（「平台狀態：…」）、`announcements_line(count: usize, text: &Text) -> String`（「平台公告 (N)」）。
  - `present::clean(text: &str) -> String`（單行、去除控制字元與雙向文字字元、連續空白合併）、`menu_label(title: &str) -> String`（`clean` 後最多 60 字元加「…」，`&` 變成 `&&`）。
  - `present::notice(outcome: &Outcome, uptime: Option<&Uptime>, lang: ContentLang, text: &Text) -> Option<Notice>`（動作一律 `NoticeAction::Status`）。
  - 新字串：`menu_platform_status`、`platform_operational`、`platform_degraded`、`platform_affected`、`menu_platform_announcements`、`notice_platform_worse_title`、`notice_platform_services`、`notice_platform_open`、`notice_platform_recovered_title`、`notice_platform_recovered_body`、`notice_platform_important_title`、`platform_list_separator`。

- [ ] **Step 1: 加入字串、`NoticeAction::Status`，並寫測試與空實作**

在 `tray/src/text.rs` 的 `texts!` 最後加入：

```rust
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
```

在 `tray/src/notice.rs`，把 `enum NoticeAction` 與 `impl NoticeAction` 整段換成：

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeAction {
    Nothing,
    Releases,
    Manager,
    /// Opens the GPUtw status page in the announcement language.
    Status,
}

impl NoticeAction {
    fn code(self) -> u16 {
        match self {
            NoticeAction::Nothing => 0,
            NoticeAction::Releases => 1,
            NoticeAction::Manager => 2,
            NoticeAction::Status => 3,
        }
    }

    fn from_code(code: u16) -> Option<Self> {
        match code {
            0 => Some(NoticeAction::Nothing),
            1 => Some(NoticeAction::Releases),
            2 => Some(NoticeAction::Manager),
            3 => Some(NoticeAction::Status),
            _ => None,
        }
    }
}
```

並在 `tray/src/notice.rs` 的 `mod tests` 裡、`long_notices_are_capped` 之後加入：

```rust
    #[test]
    fn status_page_notices_survive_encoding() {
        let notice = Notice {
            title: "GPUtw 平台狀態：效能降低".into(),
            body: "受影響的服務：SSH".into(),
            action: NoticeAction::Status,
            warning: true,
        };
        assert_eq!(Notice::decode(&notice.encode()), Some(notice));
    }
```

在 `tray/src/launch.rs`：

1. import 區加入：

```rust
use crate::lang;
use crate::platform::present::status_url;
```

2. 把 `pub fn act` 整個換成：

```rust
pub fn act(action: NoticeAction) {
    match action {
        NoticeAction::Nothing => {}
        NoticeAction::Releases => open_url(RELEASE_URL),
        NoticeAction::Manager => {
            let _ = open_manager();
        }
        NoticeAction::Status => open_url(&status_url(lang::content_lang())),
    }
}
```

在 `tray/src/platform/mod.rs` 的 `pub mod memory;` 下一行加入 `pub mod present;`（`mod` 宣告依字母順序：`feed`、`memory`、`present`、`watch`）。

建立 `tray/src/platform/present.rs`：

```rust
//! Menu lines, balloon text and the status page address.

use super::feed::{Announcement, Uptime};
use super::watch::{Change, Outcome};
use super::Level;
use crate::connections::is_bidi_control;
use crate::lang::ContentLang;
use crate::notice::{Notice, NoticeAction};
use crate::text::{fill, Text};

/// The public status page. Each announcement language has its own path.
pub const STATUS_SITE: &str = "https://gputw.ai";
const MAX_MENU_TITLE: usize = 60;

pub fn status_url(lang: ContentLang) -> String {
    let _ = lang;
    String::new()
}

pub fn level_label(level: Level, text: &Text) -> &'static str {
    match level {
        Level::Operational => text.platform_operational,
        Level::Degraded => text.platform_degraded,
        Level::Affected => text.platform_affected,
    }
}

/// 「平台狀態：…」
pub fn status_line(level: Level, text: &Text) -> String {
    fill(text.menu_platform_status, &[("state", level_label(level, text))])
}

/// 「平台公告 (N)」
pub fn announcements_line(count: usize, text: &Text) -> String {
    fill(
        text.menu_platform_announcements,
        &[("count", &count.to_string())],
    )
}

/// Text from the network on one line, without control or bidirectional formatting
/// characters, and with runs of white space collapsed.
pub fn clean(text: &str) -> String {
    text.to_owned()
}

/// A menu item: one clean line of at most 60 characters, with `&` shown literally.
pub fn menu_label(title: &str) -> String {
    let _ = MAX_MENU_TITLE;
    title.to_owned()
}

/// One balloon for everything this poll found, or `None` when there is nothing to notify.
pub fn notice(
    outcome: &Outcome,
    uptime: Option<&Uptime>,
    lang: ContentLang,
    text: &Text,
) -> Option<Notice> {
    let _ = (outcome, uptime, lang, text, is_bidi_control('a'));
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::feed::{Component, Localized};
    use crate::platform::memory::Memory;
    use crate::text::{EN, ZH};

    fn announcement(id: &str, important: bool) -> Announcement {
        Announcement {
            id: id.to_owned(),
            title: Localized {
                zh: format!("公告 {id}"),
                en: format!("Notice {id}"),
                ja: String::new(),
            },
            body: Localized {
                zh: format!("內容 {id}"),
                en: format!("Body {id}"),
                ja: String::new(),
            },
            important,
        }
    }

    fn outcome(important: Vec<Announcement>, change: Option<Change>) -> Outcome {
        Outcome {
            memory: Memory::default(),
            important,
            change,
        }
    }

    fn uptime(components: &[(&str, Option<Level>)]) -> Uptime {
        Uptime {
            overall: Some(Level::Degraded),
            components: components
                .iter()
                .map(|(name, level)| Component {
                    name: Localized {
                        zh: format!("{name} 中"),
                        en: (*name).to_owned(),
                        ja: String::new(),
                    },
                    level: *level,
                })
                .collect(),
        }
    }

    #[test]
    fn the_status_page_follows_the_announcement_language() {
        assert_eq!(
            status_url(ContentLang::Chinese),
            "https://gputw.ai/zh-TW/status"
        );
        assert_eq!(status_url(ContentLang::Japanese), "https://gputw.ai/ja/status");
        assert_eq!(status_url(ContentLang::English), "https://gputw.ai/en/status");
    }

    #[test]
    fn menu_lines_use_the_interface_language() {
        assert_eq!(status_line(Level::Operational, &ZH), "平台狀態：正常運作");
        assert_eq!(status_line(Level::Degraded, &ZH), "平台狀態：效能降低");
        assert_eq!(status_line(Level::Affected, &ZH), "平台狀態：服務受影響");
        assert_eq!(
            status_line(Level::Degraded, &EN),
            "Platform status: Degraded performance"
        );
        assert_eq!(announcements_line(2, &ZH), "平台公告 (2)");
        assert_eq!(announcements_line(1, &EN), "Platform announcements (1)");
    }

    #[test]
    fn network_text_becomes_one_clean_line() {
        assert_eq!(clean("  A\u{202E}B\r\n\tC  D\u{7}  "), "AB C D");
        assert_eq!(clean("\u{2066}\u{2069}"), "");
    }

    #[test]
    fn menu_labels_are_short_and_show_ampersands() {
        let long = format!("R&D {}", "x".repeat(70));
        assert_eq!(menu_label(&long), format!("R&&D {}…", "x".repeat(56)));
        assert_eq!(menu_label("短標題"), "短標題");
    }

    #[test]
    fn nothing_new_means_no_notice() {
        assert_eq!(notice(&outcome(Vec::new(), None), None, ContentLang::English, &EN), None);
    }

    #[test]
    fn one_important_announcement_shows_its_own_text() {
        let found = outcome(vec![announcement("a1", true)], None);
        let english = notice(&found, None, ContentLang::English, &EN).unwrap();
        assert_eq!(
            english,
            Notice {
                title: "Notice a1".into(),
                body: "Body a1".into(),
                action: NoticeAction::Status,
                warning: false,
            }
        );
        let chinese = notice(&found, None, ContentLang::Chinese, &ZH).unwrap();
        assert_eq!((chinese.title.as_str(), chinese.body.as_str()), ("公告 a1", "內容 a1"));
    }

    #[test]
    fn an_empty_announcement_body_points_to_the_status_page() {
        let mut item = announcement("a1", true);
        item.body = Localized::default();
        let shown = notice(&outcome(vec![item], None), None, ContentLang::English, &EN).unwrap();
        assert_eq!(shown.body, EN.notice_platform_open);
    }

    #[test]
    fn several_important_announcements_are_listed() {
        let found = outcome(
            vec![announcement("a1", true), announcement("a2", true)],
            None,
        );
        let shown = notice(&found, None, ContentLang::English, &EN).unwrap();
        assert_eq!(shown.title, "GPUtw important announcements (2)");
        assert_eq!(shown.body, "Notice a1\nNotice a2");
        assert_eq!(shown.action, NoticeAction::Status);
    }

    #[test]
    fn a_worse_status_names_the_affected_services() {
        let services = uptime(&[
            ("GPU instances", Some(Level::Operational)),
            ("SSH access", Some(Level::Affected)),
            ("Vault storage", Some(Level::Degraded)),
            ("Overseas", None),
        ]);
        let found = outcome(Vec::new(), Some(Change::Worse(Level::Degraded)));
        let english = notice(&found, Some(&services), ContentLang::English, &EN).unwrap();
        assert_eq!(english.title, "GPUtw platform status: Degraded performance");
        assert_eq!(english.body, "Affected services: SSH access, Vault storage");
        assert!(english.warning);
        let chinese = notice(&found, Some(&services), ContentLang::Chinese, &ZH).unwrap();
        assert_eq!(chinese.title, "GPUtw 平台狀態：效能降低");
        assert_eq!(chinese.body, "受影響的服務：SSH access 中、Vault storage 中");
    }

    #[test]
    fn a_worse_status_without_details_points_to_the_status_page() {
        let found = outcome(Vec::new(), Some(Change::Worse(Level::Affected)));
        let shown = notice(&found, None, ContentLang::English, &EN).unwrap();
        assert_eq!(shown.title, "GPUtw platform status: Service disruption");
        assert_eq!(shown.body, EN.notice_platform_open);
    }

    #[test]
    fn recovery_lists_new_important_announcements_too() {
        let found = outcome(vec![announcement("a1", true)], Some(Change::Recovered));
        let shown = notice(&found, None, ContentLang::English, &EN).unwrap();
        assert_eq!(shown.title, EN.notice_platform_recovered_title);
        assert_eq!(
            shown.body,
            format!("{}\nNotice a1", EN.notice_platform_recovered_body)
        );
        assert!(!shown.warning);
    }

    #[test]
    fn notice_text_from_the_network_is_cleaned() {
        let mut item = announcement("a1", true);
        item.title.en = "Main\u{202E}tenance\nnow".into();
        let shown = notice(&outcome(vec![item], None), None, ContentLang::English, &EN).unwrap();
        assert_eq!(shown.title, "Maintenance now");
    }
}
```

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml present`
Expected: `the_status_page_follows_the_announcement_language`、`network_text_becomes_one_clean_line`、`menu_labels_are_short_and_show_ampersands`、`one_important_announcement_shows_its_own_text`、`a_worse_status_names_the_affected_services` 等 FAIL；`menu_lines_use_the_interface_language` 與 `nothing_new_means_no_notice` PASS。

- [ ] **Step 3: 實作**

在 `tray/src/platform/present.rs` 把 `status_url`、`clean`、`menu_label`、`notice` 換成以下內容，並在 `notice` 之後加入兩個私有函式：

```rust
pub fn status_url(lang: ContentLang) -> String {
    format!("{STATUS_SITE}{}", lang.status_path())
}
```

```rust
pub fn clean(text: &str) -> String {
    let mut line = String::new();
    for c in text.chars() {
        if c.is_control() || c.is_whitespace() {
            if !line.is_empty() && !line.ends_with(' ') {
                line.push(' ');
            }
        } else if !is_bidi_control(c) {
            line.push(c);
        }
    }
    line.truncate(line.trim_end().len());
    line
}

pub fn menu_label(title: &str) -> String {
    let line = clean(title);
    let mut label: String = line.chars().take(MAX_MENU_TITLE).collect();
    if line.chars().count() > MAX_MENU_TITLE {
        label.push('…');
    }
    label.replace('&', "&&")
}

pub fn notice(
    outcome: &Outcome,
    uptime: Option<&Uptime>,
    lang: ContentLang,
    text: &Text,
) -> Option<Notice> {
    let titles: Vec<String> = outcome
        .important
        .iter()
        .map(|item| clean(item.title.pick(lang)))
        .collect();
    let (title, first, warning) = match (outcome.change, outcome.important.as_slice()) {
        (Some(Change::Worse(level)), _) => (
            fill(
                text.notice_platform_worse_title,
                &[("state", level_label(level, text))],
            ),
            services_line(uptime, lang, text),
            true,
        ),
        (Some(Change::Recovered), _) => (
            text.notice_platform_recovered_title.to_owned(),
            text.notice_platform_recovered_body.to_owned(),
            false,
        ),
        (None, []) => return None,
        (None, [only]) => return Some(single(only, lang, text)),
        (None, _) => {
            let count = titles.len().to_string();
            return Some(Notice {
                title: fill(text.notice_platform_important_title, &[("count", &count)]),
                body: titles.join("\n"),
                action: NoticeAction::Status,
                warning: false,
            });
        }
    };
    let body = [first]
        .into_iter()
        .chain(titles)
        .collect::<Vec<_>>()
        .join("\n");
    Some(Notice {
        title,
        body,
        action: NoticeAction::Status,
        warning,
    })
}

/// A single important announcement shows its own title and body.
fn single(item: &Announcement, lang: ContentLang, text: &Text) -> Notice {
    let body = clean(item.body.pick(lang));
    Notice {
        title: clean(item.title.pick(lang)),
        // An empty balloon text would hide the balloon instead of showing it.
        body: if body.is_empty() {
            text.notice_platform_open.to_owned()
        } else {
            body
        },
        action: NoticeAction::Status,
        warning: false,
    }
}

/// Names every service that is not operational, or points to the status page.
fn services_line(uptime: Option<&Uptime>, lang: ContentLang, text: &Text) -> String {
    let names: Vec<String> = uptime
        .map(|uptime| {
            uptime
                .components
                .iter()
                .filter(|component| {
                    component
                        .level
                        .is_some_and(|level| level > Level::Operational)
                })
                .map(|component| clean(component.name.pick(lang)))
                .filter(|name| !name.is_empty())
                .collect()
        })
        .unwrap_or_default();
    if names.is_empty() {
        text.notice_platform_open.to_owned()
    } else {
        fill(
            text.notice_platform_services,
            &[("services", &names.join(text.platform_list_separator))],
        )
    }
}
```

- [ ] **Step 4: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml`
Expected: 全部 PASS，包含 `present` 的 12 個測試、`notice` 新增的 `status_page_notices_survive_encoding`，以及 `text` 的 `both_languages_define_every_text_with_the_same_placeholders`（它會檢查新字串的佔位符兩種語言相同）。

- [ ] **Step 5: 檢查並 commit**

```powershell
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all -- --check
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml
cargo +1.91.0 clippy --locked --manifest-path tray/Cargo.toml --all-targets -- -D warnings
git add tray/src/text.rs tray/src/notice.rs tray/src/launch.rs tray/src/platform/mod.rs tray/src/platform/present.rs
git commit -m "Word platform status notices and open the status page in the announcement language" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

Expected：全部通過。

---

### Task 5: 讀取來源、一次輪詢與選單狀態

**Files:**
- Create: `tray/src/platform/source.rs`
- Modify: `tray/src/platform/mod.rs`（整檔替換）

**Interfaces:**
- Consumes:
  - Task 1-4 的 `Level`、`feed::{self, ANNOUNCEMENTS_PATH, UPTIME_PATH}`、`memory::Memory`、`watch::{self, Snapshot}`、`present::{self, clean}`。
  - 第 1 期：`http::get(host: &str, path: &str, bearer: Option<&Secret>) -> io::Result<Response>`、`http::Response { pub status: u32, pub body: Vec<u8> }`（Task 9）；`keys::probe::API_HOST: &str = "api.gputw.ai"`（Task 9）；`lang::ContentLang`；`text::{Text, EN, ZH}`；`notice::{Notice, NoticeAction}`。
- Produces:
  - `gputw_mcp::platform::source::StatusSource` trait：`get(&self, path: &str) -> Option<Value>`（任何失敗都是 `None`）。
  - `source::GpuTwStatus`（unit struct）：以 `http::get(API_HOST, path, None)` 讀取，只接受 HTTP 200 與合法 JSON。
  - `source::snapshot(source: &dyn StatusSource) -> Snapshot`（先讀公告再讀狀態，兩份各自獨立）。
  - 測試專用：`source::FakeSource`（`Default`；欄位 `pub documents: HashMap<&'static str, Value>`、`pub requests: RefCell<Vec<String>>`；`with(self, path: &'static str, document: Value) -> FakeSource`）。
  - `gputw_mcp::platform::POLL_INTERVAL_MS: u32 = 600_000`。
  - `platform::View { pub level: Option<Option<Level>>, pub titles: Option<Vec<String>> }`（`Clone, Debug, Default, PartialEq, Eq`；外層 `None` 表示那份文件還沒讀到或這次讀取失敗，`level` 為 `Some(None)` 表示讀到了但整體狀態是 `nodata`；`titles` 是進行中公告的標題，已依公告語言挑選並 `clean`）：`update(&mut self, newer: View)`（只覆蓋外層為 `Some` 的欄位）。
  - `platform::Check { pub view: View, pub memory: Memory, pub notice: Option<Notice> }`（`Clone, Debug`）。
  - `platform::check(source: &dyn StatusSource, previous: Option<&Memory>, lang: ContentLang, text: &Text) -> Check`。
  - `platform::Tracker`（`Debug, Default`）：`view(&self) -> &View`、`previous(&self) -> Option<Memory>`、`accept(&mut self, check: Check, delivered: bool) -> Option<Memory>`（`delivered` 為「沒有通知，或通知已顯示」；回傳要寫入 `platform-status.json` 的內容，通知沒顯示成功時回傳 `None` 且不前進）。

- [ ] **Step 1: 建立 `source.rs`**

建立 `tray/src/platform/source.rs`：

```rust
//! Reads the two status documents from the fixed GPUtw API host.

use super::feed::{self, ANNOUNCEMENTS_PATH, UPTIME_PATH};
use super::watch::Snapshot;
use crate::http;
use crate::keys::probe::API_HOST;
use serde_json::Value;

pub trait StatusSource {
    /// The JSON document at `path` on the GPUtw API host, or `None` on any failure.
    fn get(&self, path: &str) -> Option<Value>;
}

/// HTTPS only, no redirects, no cookies and no key: see `http::get`.
pub struct GpuTwStatus;

impl StatusSource for GpuTwStatus {
    fn get(&self, path: &str) -> Option<Value> {
        let response = http::get(API_HOST, path, None).ok()?;
        if response.status != 200 {
            return None;
        }
        serde_json::from_slice(&response.body).ok()
    }
}

/// Each document is read on its own, so one failing leaves the other usable.
pub fn snapshot(source: &dyn StatusSource) -> Snapshot {
    Snapshot {
        announcements: source
            .get(ANNOUNCEMENTS_PATH)
            .as_ref()
            .and_then(feed::announcements),
        uptime: source.get(UPTIME_PATH).as_ref().and_then(feed::uptime),
    }
}

#[cfg(test)]
#[derive(Default)]
pub struct FakeSource {
    pub documents: std::collections::HashMap<&'static str, Value>,
    pub requests: std::cell::RefCell<Vec<String>>,
}

#[cfg(test)]
impl FakeSource {
    pub fn with(mut self, path: &'static str, document: Value) -> Self {
        self.documents.insert(path, document);
        self
    }
}

#[cfg(test)]
impl StatusSource for FakeSource {
    fn get(&self, path: &str) -> Option<Value> {
        self.requests.borrow_mut().push(path.to_owned());
        self.documents.get(path).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::Level;
    use serde_json::json;

    #[test]
    fn each_document_is_read_on_its_own() {
        let source = FakeSource::default().with(
            UPTIME_PATH,
            json!({ "success": true, "data": { "overall": { "state": "degraded" } } }),
        );
        let snapshot = snapshot(&source);
        assert_eq!(snapshot.announcements, None);
        assert_eq!(
            snapshot.uptime.and_then(|uptime| uptime.overall),
            Some(Level::Degraded)
        );
        assert_eq!(
            *source.requests.borrow(),
            vec![ANNOUNCEMENTS_PATH, UPTIME_PATH]
        );
    }

    #[test]
    fn malformed_documents_read_as_missing() {
        let source = FakeSource::default()
            .with(
                ANNOUNCEMENTS_PATH,
                json!({ "success": true, "data": { "active": "none" } }),
            )
            .with(UPTIME_PATH, json!({ "success": false }));
        assert_eq!(snapshot(&source), Snapshot::default());
    }
}
```

- [ ] **Step 2: 寫 `mod.rs` 的測試與空實作**

把 `tray/src/platform/mod.rs` 整檔換成（`Level` 與它的 3 個測試和 Task 1 相同；`check`、`View::update`、`Tracker::accept` 先放空實作）：

```rust
//! GPUtw platform status and platform announcements. Only the process that owns the tray
//! icon polls them.

pub mod feed;
pub mod memory;
pub mod present;
pub mod source;
pub mod watch;

use crate::lang::ContentLang;
use crate::notice::Notice;
use crate::text::Text;
use memory::Memory;
use source::StatusSource;

/// Polling interval after the first check, which runs when a process takes the icon.
pub const POLL_INTERVAL_MS: u32 = 10 * 60 * 1_000;

/// How well the GPUtw platform is running. Later variants are worse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Operational,
    Degraded,
    /// Any state other than `operational`, `degraded` and `nodata`.
    Affected,
}

impl Level {
    /// `nodata` (and an empty state) takes no part in comparisons.
    pub fn from_state(state: &str) -> Option<Level> {
        match state {
            "" | "nodata" => None,
            "operational" => Some(Level::Operational),
            "degraded" => Some(Level::Degraded),
            _ => Some(Level::Affected),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Level::Operational => "operational",
            Level::Degraded => "degraded",
            Level::Affected => "affected",
        }
    }
}

/// What the tray menu shows. A field stays `None` until that document has been read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    /// `Some(None)` when the status document was read but GPUtw reports `nodata`: the menu
    /// then hides the status line instead of showing an old level.
    pub level: Option<Option<Level>>,
    /// Titles of the active announcements, in the announcement language, cleaned.
    pub titles: Option<Vec<String>>,
}

impl View {
    /// Keeps what a document that could not be read this time would otherwise erase.
    pub fn update(&mut self, newer: View) {
        let _ = newer;
    }
}

/// The result of one poll.
#[derive(Clone, Debug)]
pub struct Check {
    pub view: View,
    /// What `platform-status.json` should hold once the notice has been shown.
    pub memory: Memory,
    pub notice: Option<Notice>,
}

/// Reads both documents, applies the notification rules and words the notice. Blocks on the
/// network, so the tray runs it on a background thread.
pub fn check(
    source: &dyn StatusSource,
    previous: Option<&Memory>,
    lang: ContentLang,
    text: &Text,
) -> Check {
    let _ = (source, lang, text);
    Check {
        view: View::default(),
        memory: previous.cloned().unwrap_or_default(),
        notice: None,
    }
}

/// The tray's platform state between polls.
#[derive(Debug, Default)]
pub struct Tracker {
    view: View,
    memory: Option<Memory>,
}

impl Tracker {
    pub fn view(&self) -> &View {
        &self.view
    }

    /// What the next poll compares with. `None` until a poll has been accepted, in which case
    /// the poll reads `platform-status.json` itself.
    pub fn previous(&self) -> Option<Memory> {
        self.memory.clone()
    }

    /// Applies a finished poll. `delivered` is true when there was no notice or Windows showed
    /// it. Returns what to save, or `None` when the notice was not shown, so the next poll
    /// notifies again.
    pub fn accept(&mut self, check: Check, delivered: bool) -> Option<Memory> {
        let _ = (check, delivered);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::feed::{ANNOUNCEMENTS_PATH, UPTIME_PATH};
    use super::source::FakeSource;
    use super::*;
    use crate::notice::NoticeAction;
    use crate::text::{EN, ZH};
    use serde_json::json;

    fn documents() -> FakeSource {
        FakeSource::default()
            .with(
                ANNOUNCEMENTS_PATH,
                json!({
                    "success": true,
                    "data": {
                        "active": [
                            {
                                "id": "a1",
                                "titleZh": "維護公告",
                                "titleEn": "Maintenance",
                                "bodyEn": "Tonight",
                                "important": true
                            },
                            {
                                "id": "a2",
                                "titleZh": "新機型",
                                "titleEn": "New GPUs",
                                "important": false
                            }
                        ],
                        "history": []
                    }
                }),
            )
            .with(
                UPTIME_PATH,
                json!({
                    "success": true,
                    "data": { "overall": { "state": "operational" }, "components": [] }
                }),
            )
    }

    #[test]
    fn levels_order_operational_then_degraded_then_everything_else() {
        assert!(Level::Operational < Level::Degraded);
        assert!(Level::Degraded < Level::Affected);
        assert_eq!(Level::from_state("operational"), Some(Level::Operational));
        assert_eq!(Level::from_state("degraded"), Some(Level::Degraded));
        for state in ["outage", "major_outage", "maintenance", "Operational"] {
            assert_eq!(Level::from_state(state), Some(Level::Affected), "{state}");
        }
    }

    #[test]
    fn nodata_takes_no_part_in_comparisons() {
        assert_eq!(Level::from_state("nodata"), None);
        assert_eq!(Level::from_state(""), None);
    }

    #[test]
    fn stored_names_read_back_as_the_same_level() {
        for level in [Level::Operational, Level::Degraded, Level::Affected] {
            assert_eq!(Level::from_state(level.as_str()), Some(level));
        }
    }

    #[test]
    fn the_first_poll_notifies_important_announcements_and_fills_the_menu() {
        let source = documents();
        let check = check(&source, None, ContentLang::Chinese, &ZH);
        assert_eq!(
            check.view,
            View {
                level: Some(Some(Level::Operational)),
                titles: Some(vec!["維護公告".to_owned(), "新機型".to_owned()]),
            }
        );
        assert_eq!(check.memory.seen, ["a1", "a2"]);
        assert_eq!(check.memory.overall, Some(Level::Operational));
        let notice = check.notice.unwrap();
        assert_eq!((notice.title.as_str(), notice.body.as_str()), ("維護公告", "Tonight"));
        assert_eq!(notice.action, NoticeAction::Status);
    }

    #[test]
    fn later_polls_stay_quiet_until_something_changes() {
        let source = documents();
        let first = check(&source, None, ContentLang::English, &EN);
        let second = check(&source, Some(&first.memory), ContentLang::English, &EN);
        assert!(second.notice.is_none());
        assert_eq!(second.memory, first.memory);
        assert_eq!(second.view, first.view);
    }

    #[test]
    fn unreadable_documents_change_nothing() {
        let previous = Memory {
            seen: vec!["a1".to_owned()],
            overall: Some(Level::Degraded),
        };
        let check = check(&FakeSource::default(), Some(&previous), ContentLang::English, &EN);
        assert_eq!(check.view, View::default());
        assert_eq!(check.memory, previous);
        assert!(check.notice.is_none());
    }

    #[test]
    fn the_menu_keeps_what_a_failed_poll_could_not_read() {
        let mut view = View {
            level: Some(Some(Level::Degraded)),
            titles: Some(vec!["A".to_owned()]),
        };
        view.update(View {
            level: None,
            titles: Some(Vec::new()),
        });
        assert_eq!(
            view,
            View {
                level: Some(Some(Level::Degraded)),
                titles: Some(Vec::new()),
            }
        );
        view.update(View {
            level: Some(Some(Level::Operational)),
            titles: None,
        });
        assert_eq!(view.level, Some(Some(Level::Operational)));
        assert_eq!(view.titles, Some(Vec::new()));
    }

    #[test]
    fn a_nodata_status_clears_the_menu_line() {
        let mut view = View {
            level: Some(Some(Level::Degraded)),
            titles: None,
        };
        view.update(View {
            level: Some(None),
            titles: None,
        });
        assert_eq!(view.level, Some(None));

        let nodata = FakeSource::default().with(
            UPTIME_PATH,
            json!({ "success": true, "data": { "overall": { "state": "nodata" } } }),
        );
        let check = check(&nodata, None, ContentLang::English, &EN);
        assert_eq!(check.view.level, Some(None));
    }

    #[test]
    fn memory_advances_only_after_the_notice_was_shown() {
        let source = documents();
        let mut tracker = Tracker::default();
        let failed = tracker.accept(check(&source, None, ContentLang::English, &EN), false);
        assert_eq!(failed, None);
        assert_eq!(tracker.previous(), None);
        assert_eq!(tracker.view().level, Some(Some(Level::Operational)));

        let retry = check(&source, tracker.previous().as_ref(), ContentLang::English, &EN);
        assert!(retry.notice.is_some());
        let saved = tracker.accept(retry, true).unwrap();
        assert_eq!(saved.seen, ["a1", "a2"]);
        assert_eq!(tracker.previous(), Some(saved));
    }
}
```

- [ ] **Step 3: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml platform`
Expected: `the_first_poll_notifies_important_announcements_and_fills_the_menu`、`the_menu_keeps_what_a_failed_poll_could_not_read`、`a_nodata_status_clears_the_menu_line`、`memory_advances_only_after_the_notice_was_shown` FAIL；`source` 的 2 個測試與 `Level` 的 3 個測試 PASS。

- [ ] **Step 4: 實作**

在 `tray/src/platform/mod.rs` 把 `View::update`、`check`、`Tracker::accept` 換成：

```rust
    pub fn update(&mut self, newer: View) {
        if newer.level.is_some() {
            self.level = newer.level;
        }
        if newer.titles.is_some() {
            self.titles = newer.titles;
        }
    }
```

```rust
pub fn check(
    source: &dyn StatusSource,
    previous: Option<&Memory>,
    lang: ContentLang,
    text: &Text,
) -> Check {
    let snapshot = source::snapshot(source);
    let outcome = watch::evaluate(previous, &snapshot);
    let notice = present::notice(&outcome, snapshot.uptime.as_ref(), lang, text);
    let view = View {
        level: snapshot.uptime.as_ref().map(|uptime| uptime.overall),
        titles: snapshot.announcements.as_ref().map(|list| {
            list.iter()
                .map(|item| present::clean(item.title.pick(lang)))
                .collect()
        }),
    };
    Check {
        view,
        memory: outcome.memory,
        notice,
    }
}
```

```rust
    pub fn accept(&mut self, check: Check, delivered: bool) -> Option<Memory> {
        self.view.update(check.view);
        if !delivered {
            return None;
        }
        self.memory = Some(check.memory.clone());
        Some(check.memory)
    }
```

- [ ] **Step 5: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml platform`
Expected: `platform` 底下全部測試 PASS（`mod` 9 個、`feed` 7 個、`memory` 6 個、`watch` 9 個、`present` 12 個、`source` 2 個，共 45 個）。

- [ ] **Step 6: 檢查並 commit**

```powershell
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all -- --check
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml
cargo +1.91.0 clippy --locked --manifest-path tray/Cargo.toml --all-targets -- -D warnings
git add tray/src/platform/mod.rs tray/src/platform/source.rs
git commit -m "Poll GPUtw platform status over the fixed API host and track the menu state" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

Expected：全部通過。`GpuTwStatus` 走真實網路，不在單元測試裡呼叫；Task 6 的手動確認會用到它。

---

### Task 6: 通知區：輪詢、選單的平台區塊、氣球通知與 README

這個任務把 Task 1-5 接到通知區圖示。起點是第 1 期 Task 14 整檔替換、Task 19 刪除 `show_usage` 之後的 `tray/src/tray.rs`。輪詢沿用官方更新檢查的作法：背景執行緒做網路與檔案讀取，完成後 `PostMessageW` 回圖示視窗，在視窗程序裡更新選單、顯示氣球、寫入 `platform-status.json`。Win32 介面部分沒有單元測試（邏輯已在 Task 5 的 `Tracker` 測過），以建置、clippy 與手動確認驗證。

**Files:**
- Modify: `tray/src/tray.rs`
- Modify: `README.md`, `README.zh-TW.md`, `README.ja.md`, `README.ko.md`

**Interfaces:**
- Consumes:
  - Task 5：`platform::{self, Check, Tracker, POLL_INTERVAL_MS}`、`platform::check(source, previous, lang, text) -> Check`、`Tracker::{view, previous, accept}`、`platform::source::GpuTwStatus`。Task 2：`platform::memory::{Memory, Stored}`、`Memory::{load, save}`。
  - Task 4：`platform::present::{status_line, announcements_line, menu_label}`、`NoticeAction::Status`。
  - 第 1 期：`data::DataDir::user() -> io::Result<DataDir>`；`lang::content_lang()`；`text::{t, Text}`；`launch::act(NoticeAction)`；`tray.rs` 既有的 `Notification::show(&self, window: HWND, notice: &Notice) -> bool`（本任務改成顯示成功後才記下點擊動作）、`show_balloon`、`Notification::label`、`begin_check`、`request_close`、`receive`、`icon_data`。
  - repo 既有：`updates::automatic_checks_enabled() -> bool`（設定 `GPUTW_MCP_INSTANCE` 時為 false）。
- Produces:
  - 擁有通知區圖示的行程在圖示第一次顯示成功 20 秒後讀取一次平台狀態（一次性計時器 `STATUS_SOON_TIMER`），之後每 10 分鐘一次（計時器 `STATUS_TIMER`）。測試群組不輪詢。
  - 輪詢完成時若 20 秒內已顯示過其他氣球，通知延後 20 秒再試；`platform-status.json` 暫時讀不到時只更新選單。
  - 選單在「管理…」與「檢查官方更新」之間顯示「平台狀態：…」與「平台公告 (N)」子選單；點擊任一項開啟狀態頁。
  - 氣球通知的點擊動作為 `NoticeAction::Status`。
  - 不新增任何 `pub` 介面。

- [ ] **Step 1: import、常數與 `Notification` 欄位**

在 `tray/src/tray.rs`：

1. 把 `use crate::text::{fill, t};` 換成 `use crate::text::{fill, t, Text};`，並在 import 區加入：

```rust
use crate::data::DataDir;
use crate::lang;
use crate::platform::memory::{Memory, Stored};
use crate::platform::present::{announcements_line, menu_label, status_line};
use crate::platform::source::GpuTwStatus;
use crate::platform::{self, Check, Tracker};
use std::time::{Duration, Instant};
```

2. 在 `const UPDATE_READY: u32 = WM_APP + 2;` 下一行加入 `const STATUS_READY: u32 = WM_APP + 3;`；在 `const MANAGE: usize = 4;` 下一行加入 `const STATUS_PAGE: usize = 5;`；在 `const UPDATE_TIMER: usize = 2;` 下一行加入：

```rust
const STATUS_TIMER: usize = 3;
/// One-shot: the first platform poll, and a poll whose notice waited for another balloon.
const STATUS_SOON_TIMER: usize = 4;
const STATUS_SOON_MS: u32 = 20_000;
/// `balloon` holds only the latest click action, so a platform notice waits this long after
/// another balloon (a key notice or an update) before it takes that action over.
const BALLOON_GAP: Duration = Duration::from_secs(20);
```

3. 把 `struct Notification { … }` 整段換成：

```rust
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
    /// When a balloon was last shown, so a platform notice does not take over its click
    /// action while it is still current.
    last_balloon: Cell<Option<Instant>>,
    status_timer_started: Cell<bool>,
    platform: RefCell<Tracker>,
    /// The poll result and whether `platform-status.json` could be used for it.
    status_check: RefCell<Option<Receiver<(Check, bool)>>>,
}
```

4. 在 `Tray::new` 建立 `Box::new(Notification { … })` 的欄位清單裡，`balloon: Cell::new(NoticeAction::Nothing),` 下一行加入：

```rust
            last_balloon: Cell::new(None),
            status_timer_started: Cell::new(false),
            platform: RefCell::new(Tracker::default()),
            status_check: RefCell::new(None),
```

5. 把 `pub fn refresh` 整個換成：

```rust
    pub fn refresh(&self, ready: bool) -> bool {
        self.notification.ready.set(ready);
        let shown = self.notification.render(self.window);
        if shown && ready && !self.notification.updates_timer_started.replace(true) {
            self.notification.begin_check(self.window, false);
            unsafe { SetTimer(self.window, UPDATE_TIMER, updates::TIMER_INTERVAL_MS, None) };
        }
        // Only the process that owns the icon polls the platform status: shortly after it
        // takes the icon, so key and update notices go first, then every 10 minutes. Test
        // groups stay offline, like the automatic update check.
        if shown
            && updates::automatic_checks_enabled()
            && !self.notification.status_timer_started.replace(true)
        {
            unsafe {
                SetTimer(self.window, STATUS_SOON_TIMER, STATUS_SOON_MS, None);
                SetTimer(self.window, STATUS_TIMER, platform::POLL_INTERVAL_MS, None);
            }
        }
        shown
    }
```

- [ ] **Step 2: 輪詢與選單**

在 `impl Notification` 裡：

1. 把 `fn menu` 整個換成：

```rust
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
            if self.append_platform(menu, text) {
                AppendMenuW(menu, MF_SEPARATOR, 0, null());
            }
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
                    STATUS_PAGE => launch::act(NoticeAction::Status),
                    EXIT => self.request_close(),
                    _ => {}
                }
            }
            PostMessageW(window, WM_NULL, 0, 0);
            DestroyMenu(menu);
        }
    }
```

2. 在 `fn receive` 之後（仍在 `impl Notification` 裡）加入：

```rust
    /// Adds the platform status line and the announcements submenu, and returns whether it
    /// added anything. Nothing shows until a poll has read the documents. Every item opens
    /// the status page.
    fn append_platform(&self, menu: HMENU, text: &Text) -> bool {
        let view = self.platform.borrow().view().clone();
        let mut added = false;
        unsafe {
            // `Some(None)` is a `nodata` status: no line rather than an old level.
            if let Some(Some(level)) = view.level {
                let line = wide(&status_line(level, text));
                AppendMenuW(menu, MF_STRING, STATUS_PAGE, line.as_ptr());
                added = true;
            }
            if let Some(titles) = view.titles.filter(|titles| !titles.is_empty()) {
                let submenu = CreatePopupMenu();
                if !submenu.is_null() {
                    for title in &titles {
                        let label = wide(&menu_label(title));
                        AppendMenuW(submenu, MF_STRING, STATUS_PAGE, label.as_ptr());
                    }
                    let label = wide(&announcements_line(titles.len(), text));
                    if AppendMenuW(menu, MF_POPUP, submenu as usize, label.as_ptr()) == 0 {
                        DestroyMenu(submenu);
                    } else {
                        added = true;
                    }
                }
            }
        }
        added
    }

    /// Reads the platform status on a background thread. At most one poll runs at a time.
    fn begin_status(&self, window: HWND) {
        let mut pending = self.status_check.borrow_mut();
        if pending.is_some() {
            return;
        }
        let previous = self.platform.borrow().previous();
        let (sender, result) = mpsc::channel();
        let window_id = window as usize;
        let launch = thread::Builder::new()
            .name("GPUtw platform status".into())
            .spawn(move || {
                // Only a missing file is a first run. A file that exists but cannot be read
                // right now would otherwise notify old important announcements again.
                let (previous, remembered) = match previous {
                    Some(memory) => (Some(memory), true),
                    None => match DataDir::user().map(|dir| Memory::load(&dir)) {
                        Ok(Stored::Found(memory)) => (Some(memory), true),
                        Ok(Stored::Missing) => (None, true),
                        Ok(Stored::Unreadable) | Err(_) => (None, false),
                    },
                };
                let check = platform::check(
                    &GpuTwStatus,
                    previous.as_ref(),
                    lang::content_lang(),
                    t(),
                );
                if sender.send((check, remembered)).is_ok() {
                    unsafe { PostMessageW(window_id as HWND, STATUS_READY, 0, 0) };
                }
            });
        if launch.is_ok() {
            *pending = Some(result);
        }
    }

    fn finish_status(&self, window: HWND) {
        let received = {
            let mut pending = self.status_check.borrow_mut();
            let Some(result) = pending.as_ref() else {
                return;
            };
            let received = match result.try_recv() {
                Ok(received) => Some(received),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => None,
            };
            *pending = None;
            received
        };
        let Some((check, remembered)) = received else {
            return;
        };
        let recent = self
            .last_balloon
            .get()
            .is_some_and(|shown| shown.elapsed() < BALLOON_GAP);
        if remembered && check.notice.is_some() && recent {
            // Another balloon is still current. Update the menu now and notify shortly.
            self.platform.borrow_mut().accept(check, false);
            unsafe { SetTimer(window, STATUS_SOON_TIMER, STATUS_SOON_MS, None) };
            return;
        }
        // Show before saving: a notice Windows did not take is tried again at the next poll.
        // Without a usable `platform-status.json`, only the menu is updated and nothing is
        // notified or saved; the next poll reads the file again.
        let delivered = remembered
            && check
                .notice
                .as_ref()
                .is_none_or(|notice| self.show(window, notice));
        let saved = self.platform.borrow_mut().accept(check, delivered);
        if let (Some(memory), Ok(dir)) = (saved, DataDir::user()) {
            let _ = memory.save(&dir);
        }
    }
```

3. 把第 1 期的 `fn show` 換成以下內容（修改第 1 期的程式碼）：只有 Windows 接受了氣球，才記下它的點擊動作與時間。原本先記下動作再顯示，顯示失敗時會把畫面上另一則氣球（例如金鑰警告的 `NoticeAction::Manager`）的點擊動作改掉。

```rust
    fn show(&self, window: HWND, notice: &Notice) -> bool {
        let shown = show_balloon(window, notice);
        if shown {
            self.balloon.set(notice.action);
            self.last_balloon.set(Some(Instant::now()));
        }
        shown
    }
```

`show` 會把這則通知的動作（`NoticeAction::Status`）記在 `balloon`，所以點擊氣球時 `window_proc` 既有的 `launch::act(notification.balloon.replace(NoticeAction::Nothing))` 會開啟狀態頁，不需要另外處理。

- [ ] **Step 3: 視窗程序**

把 `unsafe extern "system" fn window_proc` 整個換成（與原本相比多了 `STATUS_READY`、`STATUS_TIMER`、`STATUS_SOON_TIMER` 三個分支，`WM_DESTROY` 也停掉兩個平台計時器）：

```rust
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
        STATUS_READY => notification.finish_status(window),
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
        WM_TIMER if wparam == STATUS_TIMER => notification.begin_status(window),
        WM_TIMER if wparam == STATUS_SOON_TIMER => {
            unsafe { KillTimer(window, STATUS_SOON_TIMER) };
            notification.begin_status(window);
        }
        WM_DESTROY => unsafe {
            KillTimer(window, UPDATE_TIMER);
            KillTimer(window, STATUS_TIMER);
            KillTimer(window, STATUS_SOON_TIMER);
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
```

- [ ] **Step 4: 建置、測試、clippy**

```powershell
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all -- --check
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml
cargo +1.91.0 clippy --locked --manifest-path tray/Cargo.toml --all-targets -- -D warnings
```

Expected：全部通過。若 clippy 指出 `tray.rs` 有未使用的 import，依提示刪除（不要刪 `Memory`、`Stored`、`GpuTwStatus`、`DataDir`、`lang`、`Duration`、`Instant`，它們在常數、`show`、`begin_status` 與 `finish_status` 使用）。

- [ ] **Step 5: 手動確認（需要互動登入的 Windows 工作階段與網路）**

測試群組不輪詢，所以這個確認在一般群組執行。開始前先結束其他使用 GPUtw MCP 的 AI 工具，讓這次啟動的行程取得通知區圖示。先打包（`--stdio` 需要套件內的 `runtime/node.exe` 與 `runtime/stdio.mjs`），備份互動使用者的 `platform-status.json`，再寫入「上一次為效能降低」的紀錄，讓第一次輪詢產生「已恢復正常運作」的氣球：

```powershell
pwsh -NoProfile -File package-windows.ps1
Remove-Item Env:GPUTW_MCP_INSTANCE -ErrorAction SilentlyContinue
$data = Join-Path $env:LOCALAPPDATA 'GPUtw-MCP'
$record = Join-Path $data 'platform-status.json'
$backup = "$record.manual-backup"
New-Item -ItemType Directory -Force $data | Out-Null
if (Test-Path -LiteralPath $record) { Move-Item -Force -LiteralPath $record -Destination $backup }
Set-Content -Encoding utf8NoBOM -LiteralPath $record -Value '{"schemaVersion":1,"seen":[],"overall":"degraded"}'
$session = @'
import json, subprocess, sys, time
process = subprocess.Popen([sys.argv[1], "--stdio"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, encoding="utf-8")
def send(**message):
    process.stdin.write(json.dumps({"jsonrpc": "2.0", **message}) + "\n")
    process.stdin.flush()
send(id=1, method="initialize", params={"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "manual-platform", "version": "0"}})
print(process.stdout.readline()[:120])
send(method="notifications/initialized")
time.sleep(float(sys.argv[2]))
process.stdin.close()
print("exit", process.wait())
'@
$exe = (Resolve-Path dist/GPUtw-MCP/gputw-mcp.exe).Path
python -I -c $session $exe 180
```

在接下來的 3 分鐘內確認：

1. 圖示出現約 20 秒後跳出氣球「GPUtw 平台已恢復正常運作」（英文介面為 “The GPUtw platform is operational again”）。若 GPUtw 當下是 `degraded`，不會有狀態氣球；若比 `degraded` 更差，改為出現「GPUtw 平台狀態：…」的警告氣球，這兩種也是正確行為。若當下有標記為重要的進行中公告，它們的標題會列在氣球內文（沒有狀態變化時，氣球就是重要公告本身）。若同時跳出金鑰或官方更新的氣球，平台氣球會晚 20 秒以上才出現。
2. 點擊平台氣球，預設瀏覽器開啟 `https://gputw.ai/zh-TW/status`（Windows 顯示語言為日文時是 `/ja/status`，其他語言為 `/en/status`）。
3. 在圖示上按右鍵：「管理…」之後、「檢查官方更新」之前有「平台狀態：…」（與目前的整體狀態一致）；有進行中公告時另有「平台公告 (N)」子選單，標題與下列指令輸出的 `titleZh`（或對應語言）一致。點擊任一項都開啟同一個狀態頁。

```powershell
(Invoke-RestMethod https://api.gputw.ai/api/config/status).data.active | Select-Object id, important, titleZh, titleEn
```

4. 檢查紀錄檔：

```powershell
Get-Content -LiteralPath $record
```

Expected：`schemaVersion` 為 1、`seen` 含上一步每個進行中公告的 `id`、`overall` 為目前的整體狀態（例如 `"operational"`）。

5. Python 印出 `exit 0` 後，確認測試群組不輪詢：以測試群組啟動 60 秒，期間不出現平台氣球，結束後該群組的資料夾裡沒有 `platform-status.json`：

```powershell
$env:GPUTW_MCP_INSTANCE = 'manual-platform'
python -I -c $session $exe 60
Test-Path -LiteralPath (Join-Path $data 'manual-platform\platform-status.json')
Remove-Item Env:GPUTW_MCP_INSTANCE
Remove-Item -Recurse -Force -LiteralPath (Join-Path $data 'manual-platform') -ErrorAction SilentlyContinue
```

Expected：`Test-Path` 印出 `False`。

6. 還原互動使用者的紀錄：

```powershell
Remove-Item -LiteralPath $record
if (Test-Path -LiteralPath $backup) { Move-Item -LiteralPath $backup -Destination $record }
```

- [ ] **Step 6: 更新四份 README**

以下的錨點文字都是第 1 期 Task 21 改寫後的內容。

`README.md`：

1. 在「Notification area」表格的 `| **Manage…** | Opens GPUtw MCP Manager. |` 下一行加入：

```markdown
| **Platform status: …** | Shows whether the GPUtw platform is operational, degraded, or disrupted. Opens the status page. |
| **Platform announcements (N)** | Lists active GPUtw platform announcements. Each one opens the status page. |
```

2. 在 `Menus and notifications use Traditional Chinese when` 開頭的那段之後加入一段：

```markdown
The process that owns the icon reads the GPUtw platform status and announcements from `api.gputw.ai` when it takes the icon and every 10 minutes after that. It sends no key and follows no redirects. New important announcements, a worse platform status, and a return to normal operation are shown in a notification (several at once are combined into one); other announcements only appear in the menu. Clicking a notification or a menu item opens the status page in Traditional Chinese, Japanese, or English, following the Windows display language.
```

`README.zh-TW.md`：

1. 在「通知區圖示」表格的 `| **管理…** | 開啟「GPUtw MCP 管理」。 |` 下一行加入：

```markdown
| **平台狀態：…** | 顯示 GPUtw 平台正常運作、效能降低或服務受影響；點選後開啟狀態頁。 |
| **平台公告 (N)** | 列出進行中的平台公告；點選任一則開啟狀態頁。 |
```

2. 在 `Windows 顯示語言為繁體中文時，選單與通知使用繁體中文` 開頭的那段之後加入一段：

```markdown
擁有圖示的行程會在取得圖示時、之後每 10 分鐘，向 `api.gputw.ai` 讀取平台狀態與平台公告，不送出金鑰，也不跟隨轉址。新的重要公告、平台狀態變差與恢復正常運作會以通知顯示（同時有多件時合併成一則）；其他公告只列在選單中。點選通知或選單項目，會依 Windows 顯示語言以繁體中文、日文或英文開啟狀態頁。
```

`README.ja.md`：

1. 在「通知領域」表格的 `| **Manage…** | GPUtw MCP Manager を開きます。 |` 下一行加入：

```markdown
| **Platform status: …** | GPUtw プラットフォームが正常か、パフォーマンスが低下しているか、障害が発生しているかを示します。クリックすると状況ページを開きます。 |
| **Platform announcements (N)** | 掲載中の GPUtw のお知らせを一覧表示します。いずれかをクリックすると状況ページを開きます。 |
```

2. 在 `メニューと通知は、Windows の表示言語が` 開頭的那段之後加入一段：

```markdown
アイコンを持つプロセスは、アイコンを取得したときと、その後 10 分ごとに `api.gputw.ai` から GPUtw プラットフォームの稼働状況とお知らせを読み込みます。キーは送信せず、リダイレクトにも従いません。新しい重要なお知らせ、稼働状況の悪化、正常への復帰は通知で表示します（同時に複数ある場合は 1 つの通知にまとめます）。その他のお知らせはメニューにだけ表示されます。通知またはメニュー項目をクリックすると、Windows の表示言語に応じて繁体字中国語、日本語、英語のいずれかの状況ページが開きます。
```

`README.ko.md`：

1. 在「알림 영역」表格的 `| **Manage…** | GPUtw MCP Manager를 엽니다. |` 下一行加入：

```markdown
| **Platform status: …** | GPUtw 플랫폼이 정상인지, 성능이 저하되었는지, 장애가 있는지 보여 줍니다. 클릭하면 상태 페이지가 열립니다. |
| **Platform announcements (N)** | 게시 중인 GPUtw 공지를 보여 줍니다. 항목을 클릭하면 상태 페이지가 열립니다. |
```

2. 在 `메뉴와 알림은 Windows 표시 언어가` 開頭的那段之後加入一段：

```markdown
아이콘을 가진 프로세스는 아이콘을 가져올 때와 그 뒤 10분마다 `api.gputw.ai`에서 GPUtw 플랫폼 상태와 공지를 읽어 옵니다. 키는 보내지 않으며 리디렉션도 따르지 않습니다. 새 중요 공지, 플랫폼 상태 악화, 정상 복구는 알림으로 표시합니다(동시에 여러 건이 있으면 하나의 알림으로 합칩니다). 그 밖의 공지는 메뉴에만 표시됩니다. 알림이나 메뉴 항목을 클릭하면 Windows 표시 언어에 따라 번체 중국어, 일본어, 영어 중 하나로 상태 페이지가 열립니다.
```

確認錨點都找得到、每份 README 各加入兩列表格與一段說明：

```powershell
Select-String -Path README.md, README.zh-TW.md, README.ja.md, README.ko.md -Pattern 'api.gputw.ai', 'Platform status: …', '平台狀態：…' | Select-Object Path, LineNumber
```

Expected：`README.md`、`README.ja.md`、`README.ko.md` 各有一行含 `Platform status: …` 與一行含 `api.gputw.ai`；`README.zh-TW.md` 有一行含 `平台狀態：…` 與一行含 `api.gputw.ai`。

- [ ] **Step 7: Commit**

```powershell
git add tray/src/tray.rs README.md README.zh-TW.md README.ja.md README.ko.md
git commit -m "Show GPUtw platform status and announcements in the tray" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

## 規格對照

| 規格 | 任務 |
| --- | --- |
| 1 第 2 期只改動通知區行程、依賴第 1 期的介面語言模組 | Task 1-6（只動 `platform/`、`tray.rs`、`notice.rs`、`launch.rs`、`text.rs`） |
| 2.2 公告依中、日、英挑選；狀態頁 `/zh-TW/status`、`/ja/status`、`/en/status`；字串集中 | Task 1（`Localized::pick`）、Task 4（`status_url`、`texts!`） |
| 2.4 `platform-status.json`：已通知的公告 `id`、上一次的整體平台狀態；暫存檔再改名；測試群組子資料夾 | Task 2（`DataDir::write_json`；`Stored` 區分缺檔與暫時讀不到）、Task 6（測試群組不輪詢，所以不會寫入子資料夾） |
| 4 資料來源兩個端點；無公開文件、失敗時靜默略過 | Task 1（`feed`）、Task 5（`source`、`View::update`；`nodata` 不是讀取失敗） |
| 4 只有擁有圖示的行程輪詢；取得圖示時一次，之後每 10 分鐘 | Task 5（`POLL_INTERVAL_MS`）、Task 6（`refresh`：取得圖示 20 秒後的 `STATUS_SOON_TIMER`、`STATUS_TIMER`；與更新檢查一樣以 `updates::automatic_checks_enabled()` 排除測試群組） |
| 4 狀態等級 `operational` < `degraded` < 其他；`nodata` 不參與比較 | Task 1（`Level`）、Task 3 |
| 4 新的進行中公告每個 `id` 只處理一次；重要公告跳氣球、一般公告只計入選單；歷史公告不通知 | Task 1（只讀 `active`）、Task 3、Task 4 |
| 4 狀態變差時通知、恢復為 `operational` 時再通知一次 | Task 3（`Change`）、Task 4 |
| 4 第一次執行記下所有進行中公告、只通知重要公告 | Task 3（第一次讀到的平台狀態只當基準、不通知）、Task 2（只有缺檔才算第一次執行） |
| 4 選單「平台狀態：…」與「平台公告 (N)」子選單；點擊項目或氣球開啟狀態頁 | Task 4（`status_line`、`announcements_line`、`NoticeAction::Status`）、Task 6 |
| 4 公告語言欄位為空時改用英文，再改用中文 | Task 1 |
| 6 查詢主機編譯時固定、只走 HTTPS、不跟隨轉址 | Task 5（`http::get(API_HOST, …, None)`） |
| 7.4 `/api/config/status` 是否能當公開 API：目前靜默降級 | Task 1、Task 5 |
| 8 單元測試：狀態等級比較、公告去重、語言對應；網路以 trait 抽換 | Task 1、3、4、5（`StatusSource`、`FakeSource`） |
