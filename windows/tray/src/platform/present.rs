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
    format!("{STATUS_SITE}{}", lang.status_path())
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
    fill(
        text.menu_platform_status,
        &[("state", level_label(level, text))],
    )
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

/// A menu item: one clean line of at most 60 characters, with `&` shown literally.
pub fn menu_label(title: &str) -> String {
    let line = clean(title);
    let mut label: String = line.chars().take(MAX_MENU_TITLE).collect();
    if line.chars().count() > MAX_MENU_TITLE {
        label.push('…');
    }
    label.replace('&', "&&")
}

/// One balloon for everything this poll found, or `None` when there is nothing to notify.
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
        assert_eq!(
            status_url(ContentLang::Japanese),
            "https://gputw.ai/ja/status"
        );
        assert_eq!(
            status_url(ContentLang::English),
            "https://gputw.ai/en/status"
        );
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
        assert_eq!(
            notice(&outcome(Vec::new(), None), None, ContentLang::English, &EN),
            None
        );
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
        assert_eq!(
            (chinese.title.as_str(), chinese.body.as_str()),
            ("公告 a1", "內容 a1")
        );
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
        assert_eq!(
            chinese.body,
            "受影響的服務：SSH access 中、Vault storage 中"
        );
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
