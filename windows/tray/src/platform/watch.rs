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
        let third = evaluate(
            Some(&second.memory),
            &snapshot(vec![item("a2", true)], None),
        );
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
        let outcome = evaluate(
            None,
            &snapshot(vec![item("a1", true), item("a1", true)], None),
        );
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
        assert!(!outcome
            .memory
            .seen
            .contains(&format!("old-{}", MAX_SEEN - 1)));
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
