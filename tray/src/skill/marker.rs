//! `.gputw-skill.json`: what GPUtw MCP installed in one Skill copy.

use crate::skill::bundle::{is_commit, is_version};
use crate::skill::layout::{Agent, CopyKind};
use crate::skill::plan::fold;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA_VERSION: u64 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marker {
    pub version: String,
    pub commit: String,
    pub agents: Vec<Agent>,
    /// Project-relative destination → `files::content_hash` (lowercase, CRLF read as LF) at
    /// install time.
    pub files: BTreeMap<String, String>,
}

impl Marker {
    /// `None` for a malformed file or an unknown schema. Entries outside `kind`'s own
    /// locations are dropped, because the file comes from the project.
    pub fn from_json(kind: CopyKind, value: &Value) -> Option<Self> {
        if value["schemaVersion"].as_u64() != Some(SCHEMA_VERSION) {
            return None;
        }
        // Shown verbatim in terminals and the manager window, so only plain versions and
        // commit ids are accepted: no escape sequences or bidirectional controls.
        let version = value["skill"]["version"]
            .as_str()
            .filter(|version| is_version(version))?
            .to_owned();
        let commit = value["skill"]["commit"]
            .as_str()
            .filter(|commit| is_commit(commit))?
            .to_owned();
        let mut agents: Vec<Agent> = value["agents"]
            .as_array()?
            .iter()
            .filter_map(Value::as_str)
            .filter_map(Agent::parse)
            .filter(|agent| agent.copy() == kind)
            .collect();
        agents.sort();
        agents.dedup();
        // Project folders ignore case, so spellings that differ only in case name one file:
        // only the first is kept, or an update could delete the file through the other one.
        let mut seen = BTreeSet::new();
        let files = value["files"]
            .as_object()?
            .iter()
            .filter(|(dest, _)| kind.owns(dest))
            .filter_map(|(dest, hash)| {
                let hash = hash.as_str()?;
                let valid = hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit());
                valid.then(|| (dest.clone(), hash.to_ascii_lowercase()))
            })
            .filter(|(dest, _)| seen.insert(fold(dest)))
            .collect();
        Some(Self {
            version,
            commit,
            agents,
            files,
        })
    }

    pub fn to_json(&self) -> Value {
        let files: Map<String, Value> = self
            .files
            .iter()
            .map(|(dest, hash)| (dest.clone(), json!(hash)))
            .collect();
        let agents: Vec<&str> = self.agents.iter().map(|agent| agent.as_str()).collect();
        json!({
            "schemaVersion": SCHEMA_VERSION,
            "skill": { "version": self.version, "commit": self.commit },
            "agents": agents,
            "files": files,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_round_trip() {
        let marker = Marker {
            version: "1.3.0".into(),
            commit: "c".repeat(40),
            agents: vec![Agent::Codex, Agent::Gemini],
            files: [(".agents/skills/gputw/SKILL.md".to_owned(), "a".repeat(64))].into(),
        };
        assert_eq!(
            Marker::from_json(CopyKind::Agents, &marker.to_json()),
            Some(marker)
        );
    }

    #[test]
    fn foreign_paths_agents_and_schemas_are_ignored() {
        let value = json!({
            "schemaVersion": 1,
            "skill": { "version": "1.3.0", "commit": "c".repeat(40) },
            "agents": ["claude", "codex", "cursor"],
            "files": {
                ".claude/skills/gputw/SKILL.md": "A".repeat(64),
                ".claude/skills/gputw/../../../Windows/win.ini": "a".repeat(64),
                ".agents/skills/gputw/SKILL.md": "a".repeat(64),
                ".claude/commands/gputw-debug.md": "not-a-hash",
            },
        });
        let marker = Marker::from_json(CopyKind::Claude, &value).unwrap();
        assert_eq!(marker.agents, [Agent::Claude]);
        assert_eq!(
            marker.files.into_iter().collect::<Vec<_>>(),
            [(".claude/skills/gputw/SKILL.md".to_owned(), "a".repeat(64))]
        );
        let newer = json!({ "schemaVersion": 2, "skill": {}, "agents": [], "files": {} });
        assert_eq!(Marker::from_json(CopyKind::Claude, &newer), None);
        for (version, commit) in [
            ("1.3.0\u{1b}]0;owned\u{7}", "c".repeat(40)),
            ("1.3.0\u{202e}", "c".repeat(40)),
            ("1.3.0", "c".repeat(39) + "\u{1b}"),
            ("1.3.0", "C".repeat(40)),
        ] {
            let crafted = json!({
                "schemaVersion": 1,
                "skill": { "version": version, "commit": commit },
                "agents": [],
                "files": {},
            });
            assert_eq!(
                Marker::from_json(CopyKind::Claude, &crafted),
                None,
                "{version:?} {commit:?}"
            );
        }
    }

    #[test]
    fn case_variants_of_one_file_keep_only_the_first() {
        let value = json!({
            "schemaVersion": 1,
            "skill": { "version": "1.3.0", "commit": "c".repeat(40) },
            "agents": ["codex"],
            "files": {
                ".agents/skills/gputw/guides/Foo.md": "a".repeat(64),
                ".agents/skills/gputw/guides/foo.md": "b".repeat(64),
                ".agents/skills/gputw/GUIDES/FOO.md": "c".repeat(64),
            },
        });
        let marker = Marker::from_json(CopyKind::Agents, &value).unwrap();
        assert_eq!(marker.files.len(), 1);
    }
}
