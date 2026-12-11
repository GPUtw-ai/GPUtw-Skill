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
        assert_eq!(
            uptime.components[1].name.pick(ContentLang::Japanese),
            "SSH access"
        );
        assert_eq!(
            uptime.components[0].name.pick(ContentLang::Chinese),
            "GPU 執行個體"
        );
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
