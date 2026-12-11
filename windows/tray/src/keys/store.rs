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
        assert_eq!(
            file.keys.keys().cloned().collect::<Vec<_>>(),
            [name("lab"), name("new")]
        );
        assert!(!file.reconcile(&[name("lab"), name("new")]));
    }
}
