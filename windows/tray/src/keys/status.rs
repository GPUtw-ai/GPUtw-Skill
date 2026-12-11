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

/// The reminder to show now, if its stage has not been shown for this key yet.
pub fn due_reminder(record: &KeyRecord, today: Date) -> Option<Reminder> {
    let stage = reminder_stage(today.days_until(record.expires?))?;
    (!record.reminders.contains(&stage)).then_some(stage)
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
        assert_eq!(
            due_reminder(&first_seen_late, today()),
            Some(Reminder::Days3)
        );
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
