//! Where each Skill copy lives in a project, and which paths a copy may manage.

use crate::skill::bundle::BundleFile;

pub const MARKER_FILE: &str = ".gputw-skill.json";
const CLAUDE_COMMANDS: &str = ".claude/commands/";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Agent {
    Claude,
    Codex,
    Gemini,
}

impl Agent {
    pub const ALL: [Agent; 3] = [Agent::Claude, Agent::Codex, Agent::Gemini];

    pub fn as_str(self) -> &'static str {
        match self {
            Agent::Claude => "claude",
            Agent::Codex => "codex",
            Agent::Gemini => "gemini",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|agent| agent.as_str() == text)
    }

    pub fn label(self) -> &'static str {
        match self {
            Agent::Claude => "Claude Code",
            Agent::Codex => "Codex",
            Agent::Gemini => "Gemini CLI",
        }
    }

    pub fn copy(self) -> CopyKind {
        match self {
            Agent::Claude => CopyKind::Claude,
            Agent::Codex | Agent::Gemini => CopyKind::Agents,
        }
    }
}

/// `claude,codex` becomes a sorted list without duplicates; an empty or unknown name is `None`.
pub fn parse_agents(text: &str) -> Option<Vec<Agent>> {
    let mut agents = text
        .split(',')
        .map(|part| Agent::parse(part.trim()))
        .collect::<Option<Vec<_>>>()?;
    agents.sort();
    agents.dedup();
    Some(agents)
}

/// "Claude Code, Codex" for messages and the manager window.
pub fn labels(agents: &[Agent]) -> String {
    let names: Vec<&str> = agents.iter().map(|agent| agent.label()).collect();
    names.join(", ")
}

/// One folder per kind. Codex and Gemini CLI share the `.agents` copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CopyKind {
    Claude,
    Agents,
}

impl CopyKind {
    pub const ALL: [CopyKind; 2] = [CopyKind::Claude, CopyKind::Agents];

    /// Project-relative, with forward slashes.
    pub fn dir(self) -> &'static str {
        match self {
            CopyKind::Claude => ".claude/skills/gputw",
            CopyKind::Agents => ".agents/skills/gputw",
        }
    }

    pub fn marker_path(self) -> String {
        format!("{}/{MARKER_FILE}", self.dir())
    }

    /// Every packaged file, plus Claude's `commands/gputw-*.md` copied to `.claude/commands/`.
    pub fn entries(self, files: &[BundleFile]) -> Vec<Entry> {
        let mut entries = Vec::new();
        for file in files {
            entries.push(Entry {
                dest: format!("{}/{}", self.dir(), file.path),
                source: file.path.clone(),
                sha256: file.sha256.clone(),
            });
            if self == CopyKind::Claude {
                if let Some(name) = file
                    .path
                    .strip_prefix("commands/")
                    .filter(|name| is_command(name))
                {
                    entries.push(Entry {
                        dest: format!("{CLAUDE_COMMANDS}{name}"),
                        source: file.path.clone(),
                        sha256: file.sha256.clone(),
                    });
                }
            }
        }
        entries
    }

    /// Marker files live in the project, where anyone with access can edit them, so every
    /// recorded path must stay inside this copy's own locations.
    pub fn owns(self, dest: &str) -> bool {
        let inside = dest
            .strip_prefix(self.dir())
            .and_then(|rest| rest.strip_prefix('/'))
            .is_some_and(is_safe_path);
        let command =
            self == CopyKind::Claude && dest.strip_prefix(CLAUDE_COMMANDS).is_some_and(is_command);
        inside || command
    }
}

/// The copies needed for a set of AI tools, in a stable order.
pub fn copies_for(agents: &[Agent]) -> Vec<CopyKind> {
    let mut copies: Vec<CopyKind> = agents.iter().map(|agent| agent.copy()).collect();
    copies.sort();
    copies.dedup();
    copies
}

/// One managed file: where it goes in the project and which packaged file it comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub dest: String,
    pub source: String,
    pub sha256: String,
}

fn is_command(name: &str) -> bool {
    name.starts_with("gputw-") && name.ends_with(".md") && is_safe_component(name)
}

pub fn is_safe_path(path: &str) -> bool {
    path.split('/').all(is_safe_component)
}

/// A plain file or folder name: no leading dot, no separators, no Windows device names.
pub fn is_safe_component(part: &str) -> bool {
    let mut bytes = part.bytes();
    let first = bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'));
    first
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        && !part.ends_with('.')
        && !is_device_name(part)
}

fn is_device_name(part: &str) -> bool {
    let stem = part
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    let numbered = stem.len() == 4
        && (stem.starts_with("COM") || stem.starts_with("LPT"))
        && stem.as_bytes()[3].is_ascii_digit();
    numbered || matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str) -> BundleFile {
        BundleFile {
            path: path.to_owned(),
            sha256: "a".repeat(64),
        }
    }

    #[test]
    fn agent_lists_parse_sorted_and_unique() {
        assert_eq!(
            parse_agents("gemini, claude,gemini"),
            Some(vec![Agent::Claude, Agent::Gemini])
        );
        assert_eq!(parse_agents(""), None);
        assert_eq!(labels(&[Agent::Codex, Agent::Gemini]), "Codex, Gemini CLI");
        assert_eq!(parse_agents("claude,cursor"), None);
        assert_eq!(
            copies_for(&[Agent::Gemini, Agent::Codex]),
            vec![CopyKind::Agents]
        );
        assert_eq!(
            copies_for(&Agent::ALL),
            vec![CopyKind::Claude, CopyKind::Agents]
        );
    }

    #[test]
    fn claude_commands_are_also_copied_to_the_commands_folder() {
        let files = [
            file("SKILL.md"),
            file("commands/gputw-debug.md"),
            file("commands/notes.md"),
        ];
        let claude: Vec<String> = CopyKind::Claude
            .entries(&files)
            .into_iter()
            .map(|entry| entry.dest)
            .collect();
        assert_eq!(
            claude,
            [
                ".claude/skills/gputw/SKILL.md",
                ".claude/skills/gputw/commands/gputw-debug.md",
                ".claude/commands/gputw-debug.md",
                ".claude/skills/gputw/commands/notes.md",
            ]
        );
        let agents: Vec<String> = CopyKind::Agents
            .entries(&files)
            .into_iter()
            .map(|entry| entry.dest)
            .collect();
        assert_eq!(
            agents,
            [
                ".agents/skills/gputw/SKILL.md",
                ".agents/skills/gputw/commands/gputw-debug.md",
                ".agents/skills/gputw/commands/notes.md",
            ]
        );
    }

    #[test]
    fn copies_own_only_their_own_locations() {
        assert!(CopyKind::Claude.owns(".claude/skills/gputw/guides/00-getting-started.md"));
        assert!(CopyKind::Claude.owns(".claude/commands/gputw-deploy.md"));
        assert!(CopyKind::Agents.owns(".agents/skills/gputw/SKILL.md"));
        for dest in [
            ".claude/commands/other.md",
            ".claude/skills/gputw/../../../outside.md",
            ".claude/skills/gputw/.gputw-skill.json",
            ".claude/skills/gputw",
            ".claude/skills/gputw/",
            ".claude/skills/gputw//SKILL.md",
            ".claude/skills/gputw/a\\b.md",
            ".claude/skills/gputw/CON.md",
            ".claude/skills/gputwx/SKILL.md",
            "C:/Windows/win.ini",
        ] {
            assert!(!CopyKind::Claude.owns(dest), "{dest}");
        }
        assert!(!CopyKind::Agents.owns(".claude/commands/gputw-deploy.md"));
        assert!(!CopyKind::Agents.owns(".claude/skills/gputw/SKILL.md"));
    }

    #[test]
    fn safe_components_reject_dots_and_device_names() {
        for part in [
            "SKILL.md",
            "00-start.md",
            "gputw_client.py",
            "lang-standards",
        ] {
            assert!(is_safe_component(part), "{part}");
        }
        for part in [
            "",
            ".",
            "..",
            ".hidden",
            "a b",
            "a:b",
            "nul",
            "COM1.txt",
            "lpt9",
            "trailing.",
        ] {
            assert!(!is_safe_component(part), "{part}");
        }
    }
}
