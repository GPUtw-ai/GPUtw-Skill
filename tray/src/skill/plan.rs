//! Per-file update decisions. Pure: callers supply the local hashes and apply the steps.

use crate::skill::layout::Entry;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// New file, nothing at the destination.
    Install,
    /// Unchanged since install; replaced with the new version.
    Update,
    /// Already identical to the new version.
    Unchanged,
    /// New file that already exists with exactly the new content.
    Adopt,
    /// Local change, kept.
    KeepChanged,
    /// Deleted locally, not put back.
    KeepDeleted,
    /// New in this version, but a file the user created already sits there.
    KeepUnmanaged,
    /// Removed from the new version and unchanged locally; deleted.
    Remove,
    /// Removed from the new version but changed locally; kept.
    KeepRemoved,
    /// Removed from the new version and already gone locally.
    Forget,
    /// Forced: replaces a local change or restores a deleted file.
    Overwrite,
    /// Forced: deletes a changed file that the new version removed.
    ForceRemove,
}

impl Action {
    pub fn writes(self) -> bool {
        matches!(self, Action::Install | Action::Update | Action::Overwrite)
    }

    pub fn deletes(self) -> bool {
        matches!(self, Action::Remove | Action::ForceRemove)
    }

    /// Files reported as keeping a local change.
    pub fn kept(self) -> bool {
        matches!(
            self,
            Action::KeepChanged | Action::KeepRemoved | Action::KeepUnmanaged
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub dest: String,
    pub action: Action,
    /// The packaged file to copy from, when the new version has one.
    pub source: Option<String>,
    /// The hash to record in the marker after the update, or `None` to drop the entry.
    pub recorded: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Force {
    Nothing,
    All,
    /// Project-relative destinations, with forward slashes.
    Files(BTreeSet<String>),
}

impl Force {
    fn covers(&self, dest: &str) -> bool {
        match self {
            Force::Nothing => false,
            Force::All => true,
            Force::Files(files) => files.iter().any(|file| same_dest(file, dest)),
        }
    }
}

/// Project folders on Windows ignore case, so two spellings of a destination are one file.
pub fn fold(dest: &str) -> String {
    dest.to_lowercase()
}

pub fn same_dest(first: &str, second: &str) -> bool {
    fold(first) == fold(second)
}

/// `map` keyed by `fold`ed destination; the first spelling in order wins.
fn folded(map: &BTreeMap<String, String>) -> BTreeMap<String, &String> {
    let mut by_key = BTreeMap::new();
    for (dest, hash) in map {
        by_key.entry(fold(dest)).or_insert(hash);
    }
    by_key
}

/// `installed` is the marker's destination → hash at install time; `local` holds the hash of
/// every destination that currently exists.
pub fn plan(
    installed: &BTreeMap<String, String>,
    entries: &[Entry],
    local: &BTreeMap<String, String>,
    force: &Force,
) -> Vec<Step> {
    let installed_by = folded(installed);
    let local_by = folded(local);
    let mut steps = Vec::new();
    for entry in entries {
        let key = fold(&entry.dest);
        let before = installed_by.get(&key).copied();
        let forced = force.covers(&entry.dest);
        let action = match (before, local_by.get(&key).copied()) {
            (Some(_), None) if forced => Action::Overwrite,
            (Some(_), None) => Action::KeepDeleted,
            (Some(_), Some(current)) if *current == entry.sha256 => Action::Unchanged,
            (Some(before), Some(current)) if current == before => Action::Update,
            (Some(_), Some(_)) if forced => Action::Overwrite,
            (Some(_), Some(_)) => Action::KeepChanged,
            (None, None) => Action::Install,
            (None, Some(current)) if *current == entry.sha256 => Action::Adopt,
            // Never installed by us, so not a local change: even --force-all leaves it.
            (None, Some(_)) => Action::KeepUnmanaged,
        };
        let recorded = match action {
            Action::KeepChanged | Action::KeepDeleted => before.cloned(),
            Action::KeepUnmanaged => None,
            _ => Some(entry.sha256.clone()),
        };
        steps.push(Step {
            dest: entry.dest.clone(),
            action,
            source: Some(entry.source.clone()),
            recorded,
        });
    }
    // A destination the new version still has under another spelling is the same file, so it
    // is never removed; two spellings of one removed file are handled once.
    let mut seen: BTreeSet<String> = entries.iter().map(|entry| fold(&entry.dest)).collect();
    for (dest, before) in installed {
        let key = fold(dest);
        if !seen.insert(key.clone()) {
            continue;
        }
        let action = match local_by.get(&key).copied() {
            None => Action::Forget,
            Some(hash) if hash == before => Action::Remove,
            Some(_) if force.covers(dest) => Action::ForceRemove,
            Some(_) => Action::KeepRemoved,
        };
        steps.push(Step {
            dest: dest.clone(),
            action,
            source: None,
            recorded: (action == Action::KeepRemoved).then(|| before.clone()),
        });
    }
    steps
}

/// The marker's new file list. Kept files keep their old install hash, so the next update
/// still sees them as local changes.
pub fn recorded(steps: &[Step]) -> BTreeMap<String, String> {
    steps
        .iter()
        .filter_map(|step| Some((step.dest.clone(), step.recorded.clone()?)))
        .collect()
}

/// Installed files that now differ (local changes) and installed files that are gone.
pub fn local_changes(
    installed: &BTreeMap<String, String>,
    local: &BTreeMap<String, String>,
) -> (Vec<String>, Vec<String>) {
    let mut changed = Vec::new();
    let mut deleted = Vec::new();
    for (dest, before) in installed {
        match local.get(dest) {
            None => deleted.push(dest.clone()),
            Some(hash) if hash != before => changed.push(dest.clone()),
            Some(_) => {}
        }
    }
    (changed, deleted)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OLD: &str = "1111111111111111111111111111111111111111111111111111111111111111";
    const NEW: &str = "2222222222222222222222222222222222222222222222222222222222222222";
    const EDITED: &str = "3333333333333333333333333333333333333333333333333333333333333333";
    const DEST: &str = ".agents/skills/gputw/SKILL.md";

    fn entry(hash: &str) -> Entry {
        Entry {
            dest: DEST.to_owned(),
            source: "SKILL.md".to_owned(),
            sha256: hash.to_owned(),
        }
    }

    fn map(hash: Option<&str>) -> BTreeMap<String, String> {
        hash.map(|hash| (DEST.to_owned(), hash.to_owned()))
            .into_iter()
            .collect()
    }

    /// One file: installed hash, new packaged hash (None when the new version removed it),
    /// local hash (None when missing).
    fn decide(
        installed: Option<&str>,
        new: Option<&str>,
        local: Option<&str>,
        force: &Force,
    ) -> Step {
        let entries: Vec<Entry> = new.map(entry).into_iter().collect();
        let steps = plan(&map(installed), &entries, &map(local), force);
        assert_eq!(steps.len(), 1);
        steps.into_iter().next().unwrap()
    }

    #[test]
    fn unchanged_files_follow_the_new_version() {
        let step = decide(Some(OLD), Some(NEW), Some(OLD), &Force::Nothing);
        assert_eq!(step.action, Action::Update);
        assert_eq!(step.recorded.as_deref(), Some(NEW));
        let same = decide(Some(OLD), Some(OLD), Some(OLD), &Force::Nothing);
        assert_eq!(same.action, Action::Unchanged);
    }

    #[test]
    fn local_changes_are_kept_with_the_old_install_hash() {
        let step = decide(Some(OLD), Some(NEW), Some(EDITED), &Force::Nothing);
        assert_eq!(step.action, Action::KeepChanged);
        assert_eq!(step.recorded.as_deref(), Some(OLD));
        assert!(step.action.kept() && !step.action.writes());
    }

    #[test]
    fn deleted_files_are_not_put_back() {
        let step = decide(Some(OLD), Some(NEW), None, &Force::Nothing);
        assert_eq!(step.action, Action::KeepDeleted);
        assert_eq!(step.recorded.as_deref(), Some(OLD));
    }

    #[test]
    fn files_removed_upstream_are_deleted_only_when_unchanged() {
        let removed = decide(Some(OLD), None, Some(OLD), &Force::Nothing);
        assert_eq!(removed.action, Action::Remove);
        assert_eq!(removed.recorded, None);
        let kept = decide(Some(OLD), None, Some(EDITED), &Force::Nothing);
        assert_eq!(kept.action, Action::KeepRemoved);
        assert_eq!(kept.recorded.as_deref(), Some(OLD));
        let gone = decide(Some(OLD), None, None, &Force::Nothing);
        assert_eq!(gone.action, Action::Forget);
        assert_eq!(gone.recorded, None);
    }

    #[test]
    fn user_files_are_never_touched() {
        let step = decide(None, Some(NEW), Some(EDITED), &Force::Nothing);
        assert_eq!(step.action, Action::KeepUnmanaged);
        assert_eq!(step.recorded, None);
        let identical = decide(None, Some(NEW), Some(NEW), &Force::Nothing);
        assert_eq!(identical.action, Action::Adopt);
        let fresh = decide(None, Some(NEW), None, &Force::Nothing);
        assert_eq!(fresh.action, Action::Install);
        assert_eq!(fresh.recorded.as_deref(), Some(NEW));
    }

    #[test]
    fn force_overwrites_only_the_named_files() {
        let named = Force::Files([DEST.to_owned()].into());
        let other = Force::Files([".agents/skills/gputw/LICENSE".to_owned()].into());
        assert_eq!(
            decide(Some(OLD), Some(NEW), Some(EDITED), &named).action,
            Action::Overwrite
        );
        assert_eq!(
            decide(Some(OLD), Some(NEW), Some(EDITED), &other).action,
            Action::KeepChanged
        );
        assert_eq!(
            decide(Some(OLD), Some(NEW), None, &Force::All).action,
            Action::Overwrite
        );
        assert_eq!(
            decide(Some(OLD), None, Some(EDITED), &Force::All).action,
            Action::ForceRemove
        );
        assert_eq!(
            decide(None, Some(NEW), Some(EDITED), &Force::All).action,
            Action::KeepUnmanaged
        );
        assert_eq!(
            decide(Some(OLD), Some(NEW), Some(EDITED), &Force::All)
                .recorded
                .as_deref(),
            Some(NEW)
        );
    }

    #[test]
    fn recorded_hashes_and_local_changes() {
        let steps = vec![decide(Some(OLD), Some(NEW), Some(EDITED), &Force::Nothing)];
        assert_eq!(recorded(&steps), map(Some(OLD)));
        let (changed, deleted) = local_changes(&map(Some(OLD)), &map(Some(EDITED)));
        assert_eq!((changed, deleted), (vec![DEST.to_owned()], Vec::new()));
        let (changed, deleted) = local_changes(&map(Some(OLD)), &BTreeMap::new());
        assert_eq!((changed, deleted), (Vec::new(), vec![DEST.to_owned()]));
    }

    #[test]
    fn case_only_renames_keep_the_file() {
        const UPPER: &str = ".agents/skills/gputw/guides/Foo.md";
        const LOWER: &str = ".agents/skills/gputw/guides/foo.md";
        let entry = |hash: &str| Entry {
            dest: LOWER.to_owned(),
            source: "guides/foo.md".to_owned(),
            sha256: hash.to_owned(),
        };
        let installed: BTreeMap<String, String> = [(UPPER.to_owned(), OLD.to_owned())].into();
        // On a case-insensitive folder both spellings read the same file.
        let local: BTreeMap<String, String> = [
            (UPPER.to_owned(), OLD.to_owned()),
            (LOWER.to_owned(), OLD.to_owned()),
        ]
        .into();
        let same = plan(&installed, &[entry(OLD)], &local, &Force::Nothing);
        assert_eq!(same.len(), 1);
        assert_eq!(same[0].dest, LOWER);
        assert_eq!(same[0].action, Action::Unchanged);
        assert_eq!(same[0].recorded.as_deref(), Some(OLD));
        let changed = plan(&installed, &[entry(NEW)], &local, &Force::Nothing);
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0].action, Action::Update);
        let edited: BTreeMap<String, String> = [(UPPER.to_owned(), EDITED.to_owned())].into();
        let forced = Force::Files([UPPER.to_owned()].into());
        let kept = plan(&installed, &[entry(NEW)], &edited, &forced);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].action, Action::Overwrite);
        // Two spellings of one removed file delete it once.
        let twice: BTreeMap<String, String> = [
            (UPPER.to_owned(), OLD.to_owned()),
            (LOWER.to_owned(), OLD.to_owned()),
        ]
        .into();
        let removed = plan(&twice, &[], &local, &Force::Nothing);
        assert_eq!(removed.len(), 1);
        assert_eq!(removed[0].action, Action::Remove);
    }
}
