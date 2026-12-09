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
        fs::write(
            test.dir.root().join(FILE),
            br#"{"schemaVersion":2,"seen":[]}"#,
        )
        .unwrap();
        assert_eq!(Memory::load(&test.dir), Stored::Missing);
    }

    #[test]
    fn the_file_carries_its_schema_version() {
        let value = Memory::default().to_json();
        assert_eq!(
            value,
            json!({ "schemaVersion": 1, "seen": [], "overall": null })
        );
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
