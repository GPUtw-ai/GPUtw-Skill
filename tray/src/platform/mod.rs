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
use std::cell::RefCell;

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
        if newer.level.is_some() {
            self.level = newer.level;
        }
        if newer.titles.is_some() {
            self.titles = newer.titles;
        }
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

/// What the tray does once a poll has been applied.
#[derive(Debug, PartialEq, Eq)]
pub enum Finish {
    /// Another balloon is still current. The menu is updated; notify again shortly.
    Defer,
    /// Save nothing: there was no usable `platform-status.json`, or Windows did not show
    /// the notice. The next poll tries again.
    Keep,
    /// Save this to `platform-status.json`.
    Save(Memory),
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

    /// Applies a finished poll and shows its notice through `show`, which returns whether
    /// Windows took it. `remembered` is false when `platform-status.json` exists but could
    /// not be read: then only the menu is updated, and nothing is shown or saved. `recent`
    /// is true while another balloon is still current. `tracker` is not borrowed while
    /// `show` runs, since showing a balloon can dispatch messages to the tray window.
    pub fn finish(
        tracker: &RefCell<Tracker>,
        check: Check,
        remembered: bool,
        recent: bool,
        show: impl FnOnce(&Notice) -> bool,
    ) -> Finish {
        if remembered && check.notice.is_some() && recent {
            tracker.borrow_mut().accept(check, false);
            return Finish::Defer;
        }
        // Show before saving: a notice Windows did not take is tried again at the next poll.
        let delivered = remembered && check.notice.as_ref().is_none_or(show);
        match tracker.borrow_mut().accept(check, delivered) {
            Some(memory) => Finish::Save(memory),
            None => Finish::Keep,
        }
    }

    /// Applies a finished poll. `delivered` is true when there was no notice or Windows showed
    /// it. Returns what to save, or `None` when the notice was not shown, so the next poll
    /// notifies again.
    pub fn accept(&mut self, check: Check, delivered: bool) -> Option<Memory> {
        self.view.update(check.view);
        if !delivered {
            return None;
        }
        self.memory = Some(check.memory.clone());
        Some(check.memory)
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
        assert_eq!(
            (notice.title.as_str(), notice.body.as_str()),
            ("維護公告", "Tonight")
        );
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
        let check = check(
            &FakeSource::default(),
            Some(&previous),
            ContentLang::English,
            &EN,
        );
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

        let retry = check(
            &source,
            tracker.previous().as_ref(),
            ContentLang::English,
            &EN,
        );
        assert!(retry.notice.is_some());
        let saved = tracker.accept(retry, true).unwrap();
        assert_eq!(saved.seen, ["a1", "a2"]);
        assert_eq!(tracker.previous(), Some(saved));
    }

    fn first_poll() -> Check {
        check(&documents(), None, ContentLang::English, &EN)
    }

    /// Runs `Tracker::finish` and reports whether it asked to show the notice.
    fn finish(
        tracker: &RefCell<Tracker>,
        check: Check,
        remembered: bool,
        recent: bool,
        shown: bool,
    ) -> (Finish, bool) {
        let mut asked = false;
        let finish = Tracker::finish(tracker, check, remembered, recent, |_| {
            // The tray may read the tracker while the balloon is being shown.
            assert!(tracker.try_borrow_mut().is_ok());
            asked = true;
            shown
        });
        (finish, asked)
    }

    #[test]
    fn a_notice_waits_while_another_balloon_is_current() {
        let tracker = RefCell::new(Tracker::default());
        let (finish, asked) = finish(&tracker, first_poll(), true, true, true);
        assert_eq!(finish, Finish::Defer);
        assert!(!asked);
        assert_eq!(tracker.borrow().previous(), None);
        assert_eq!(
            tracker.borrow().view().level,
            Some(Some(Level::Operational))
        );
    }

    #[test]
    fn a_poll_without_a_notice_is_not_deferred() {
        let tracker = RefCell::new(Tracker::default());
        let first = first_poll();
        let quiet = check(&documents(), Some(&first.memory), ContentLang::English, &EN);
        let (finish, asked) = finish(&tracker, quiet, true, true, false);
        assert_eq!(finish, Finish::Save(first.memory));
        assert!(!asked);
    }

    #[test]
    fn an_unreadable_record_file_updates_only_the_menu() {
        let tracker = RefCell::new(Tracker::default());
        let (finish, asked) = finish(&tracker, first_poll(), false, false, true);
        assert_eq!(finish, Finish::Keep);
        assert!(!asked);
        assert_eq!(tracker.borrow().previous(), None);
        assert_eq!(
            tracker.borrow().view().level,
            Some(Some(Level::Operational))
        );
    }

    #[test]
    fn a_notice_windows_did_not_show_is_not_saved() {
        let tracker = RefCell::new(Tracker::default());
        let (finish, asked) = finish(&tracker, first_poll(), true, false, false);
        assert_eq!(finish, Finish::Keep);
        assert!(asked);
        assert_eq!(tracker.borrow().previous(), None);
    }

    #[test]
    fn a_shown_notice_is_saved() {
        let tracker = RefCell::new(Tracker::default());
        let expected = first_poll().memory;
        let (finish, asked) = finish(&tracker, first_poll(), true, false, true);
        assert_eq!(finish, Finish::Save(expected.clone()));
        assert!(asked);
        assert_eq!(tracker.borrow().previous(), Some(expected));
    }
}
