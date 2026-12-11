//! `skill-projects.json`: project folders with a Skill copy on this computer, and their pins.

use crate::data::DataDir;
use serde_json::{json, Value};
use std::io;
use std::path::{Path, PathBuf};

pub const FILE: &str = "skill-projects.json";
const SCHEMA_VERSION: u64 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectEntry {
    pub path: PathBuf,
    pub pinned: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectList {
    pub entries: Vec<ProjectEntry>,
}

impl ProjectList {
    pub fn from_json(value: &Value) -> Self {
        let mut list = Self::default();
        for item in value["projects"].as_array().into_iter().flatten() {
            let Some(path) = item["path"].as_str().map(PathBuf::from) else {
                continue;
            };
            if path.is_absolute() && list.find(&path).is_none() {
                list.entries.push(ProjectEntry {
                    path,
                    pinned: item["pinned"].as_bool().unwrap_or(false),
                });
            }
        }
        list
    }

    pub fn to_json(&self) -> Value {
        let projects: Vec<Value> = self
            .entries
            .iter()
            .map(
                |entry| json!({ "path": entry.path.display().to_string(), "pinned": entry.pinned }),
            )
            .collect();
        json!({ "schemaVersion": SCHEMA_VERSION, "projects": projects })
    }

    pub fn load(dir: &DataDir) -> Self {
        dir.read_json(FILE)
            .map(|value| Self::from_json(&value))
            .unwrap_or_default()
    }

    pub fn save(&self, dir: &DataDir) -> io::Result<()> {
        dir.write_json(FILE, &self.to_json())
    }

    pub fn find(&self, path: &Path) -> Option<usize> {
        self.entries
            .iter()
            .position(|entry| same_path(&entry.path, path))
    }

    pub fn is_pinned(&self, path: &Path) -> bool {
        self.find(path)
            .is_some_and(|index| self.entries[index].pinned)
    }

    /// Adds an unpinned entry unless the folder is already listed.
    pub fn add(&mut self, path: &Path) {
        if self.find(path).is_none() {
            self.entries.push(ProjectEntry {
                path: path.to_path_buf(),
                pinned: false,
            });
            self.entries
                .sort_by_key(|entry| entry.path.to_string_lossy().to_lowercase());
        }
    }

    pub fn set_pinned(&mut self, path: &Path, pinned: bool) {
        self.add(path);
        if let Some(index) = self.find(path) {
            self.entries[index].pinned = pinned;
        }
    }
}

/// Windows paths compare without regard to case or a trailing separator.
pub fn same_path(first: &Path, second: &Path) -> bool {
    let normalize = |path: &Path| path.to_string_lossy().trim_end_matches('\\').to_lowercase();
    normalize(first) == normalize(second)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::TestDir;

    #[test]
    fn projects_round_trip_and_keep_pins() {
        let test = TestDir::create();
        let mut list = ProjectList::default();
        list.add(Path::new(r"C:\work\b"));
        list.add(Path::new(r"C:\work\A"));
        list.add(Path::new(r"c:\WORK\a\"));
        list.set_pinned(Path::new(r"C:\work\b"), true);
        list.save(&test.dir).unwrap();
        let loaded = ProjectList::load(&test.dir);
        assert_eq!(loaded, list);
        assert_eq!(loaded.entries.len(), 2);
        assert_eq!(loaded.entries[0].path, Path::new(r"C:\work\A"));
        assert!(loaded.is_pinned(Path::new(r"c:\work\B")));
        assert!(!loaded.is_pinned(Path::new(r"C:\work\A")));
    }

    #[test]
    fn relative_and_malformed_entries_are_dropped() {
        let list = ProjectList::from_json(&json!({ "projects": [
            { "path": "relative\\folder" },
            { "pinned": true },
            { "path": "C:\\ok", "pinned": "yes" },
        ]}));
        assert_eq!(
            list.entries,
            [ProjectEntry {
                path: PathBuf::from(r"C:\ok"),
                pinned: false
            }]
        );
        assert_eq!(
            ProjectList::from_json(&json!("bad")),
            ProjectList::default()
        );
    }
}
