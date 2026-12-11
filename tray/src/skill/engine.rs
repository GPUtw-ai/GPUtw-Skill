//! Install, update and inspect Skill copies in project folders.

use crate::data::DataDir;
use crate::skill::bundle::{version_parts, Bundle};
use crate::skill::diff;
use crate::skill::files::{content_hash, ProjectRoot};
use crate::skill::layout::{copies_for, Agent, CopyKind};
use crate::skill::marker::Marker;
use crate::skill::plan::{self, Action, Force, Step};
use crate::skill::projects::{ProjectEntry, ProjectList};
use crate::text::{fill, t, Text};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum SkillError {
    /// The project folder does not exist.
    Missing(PathBuf),
    /// The folder has no Skill copy installed by GPUtw MCP.
    NotInstalled(PathBuf),
    /// A copy's folder exists without a marker file, so it is not ours.
    Unmanaged(PathBuf),
    /// A marker file exists but cannot be read.
    Marker(PathBuf),
    /// The project's copy comes from a newer package; updating would downgrade it, so only
    /// `SkillService::downgrade` does.
    Newer(PathBuf),
    /// A packaged file is missing or does not match its pinned hash.
    Bundle(String),
    /// `--force` named a file this project does not manage.
    UnknownFile(String),
    Io(io::Error),
}

impl fmt::Display for SkillError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = t();
        let shown =
            |template: &str, path: &Path| fill(template, &[("path", &path.display().to_string())]);
        let message = match self {
            SkillError::Missing(path) => shown(text.skill_folder_missing, path),
            SkillError::NotInstalled(path) => shown(text.skill_not_installed, path),
            SkillError::Unmanaged(path) => shown(text.skill_unmanaged, path),
            SkillError::Marker(path) => shown(text.skill_marker_invalid, path),
            SkillError::Newer(path) => shown(text.skill_newer_copy, path),
            SkillError::Bundle(path) => fill(text.skill_bundle_damaged, &[("path", path)]),
            SkillError::UnknownFile(path) => fill(text.skill_unknown_file, &[("path", path)]),
            SkillError::Io(error) => error.to_string(),
        };
        formatter.write_str(&message)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillState {
    Latest,
    UpdateAvailable,
    LocalChanges,
    Pinned,
    /// A copy comes from a newer package than this one; updates leave the project alone.
    NewerThanPackage,
}

impl SkillState {
    pub fn as_str(self) -> &'static str {
        match self {
            SkillState::Latest => "latest",
            SkillState::UpdateAvailable => "update-available",
            SkillState::LocalChanges => "local-changes",
            SkillState::Pinned => "pinned",
            SkillState::NewerThanPackage => "newer-than-package",
        }
    }

    pub fn label(self, text: &Text) -> &'static str {
        match self {
            SkillState::Latest => text.skill_state_latest,
            SkillState::UpdateAvailable => text.skill_state_update,
            SkillState::LocalChanges => text.skill_state_changes,
            SkillState::Pinned => text.skill_state_pinned,
            SkillState::NewerThanPackage => text.skill_state_newer,
        }
    }
}

#[derive(Clone, Debug)]
pub struct CopyStatus {
    pub kind: CopyKind,
    pub agents: Vec<Agent>,
    pub version: String,
    pub commit: String,
    /// The packaged Skill is newer than this copy.
    pub update_available: bool,
    /// This copy is newer than the packaged Skill (installed by a newer package).
    pub newer_than_package: bool,
    pub changed: Vec<String>,
    pub deleted: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct ProjectStatus {
    pub path: PathBuf,
    pub pinned: bool,
    pub copies: Vec<CopyStatus>,
}

impl ProjectStatus {
    /// Pinned projects are never shown as updatable, and a project with a copy from a newer
    /// package is not updatable either, even when another copy is older.
    pub fn state(&self) -> SkillState {
        if self.pinned {
            SkillState::Pinned
        } else if self.newer_than_package() {
            SkillState::NewerThanPackage
        } else if self.copies.iter().any(|copy| copy.update_available) {
            SkillState::UpdateAvailable
        } else if self.copies.iter().any(|copy| !copy.changed.is_empty()) {
            SkillState::LocalChanges
        } else {
            SkillState::Latest
        }
    }

    /// True when any copy comes from a newer package, so `update` refuses the project.
    pub fn newer_than_package(&self) -> bool {
        self.copies.iter().any(|copy| copy.newer_than_package)
    }

    pub fn agents(&self) -> Vec<Agent> {
        self.copies
            .iter()
            .flat_map(|copy| copy.agents.iter().copied())
            .collect()
    }

    /// For example "1.4.0（3 個檔案保留本地修改）".
    pub fn version_label(&self, text: &Text) -> String {
        let mut versions: Vec<&str> = self
            .copies
            .iter()
            .map(|copy| copy.version.as_str())
            .collect();
        versions.sort_unstable();
        versions.dedup();
        let version = versions.join(" / ");
        let changed: usize = self.copies.iter().map(|copy| copy.changed.len()).sum();
        if changed == 0 {
            version
        } else {
            let template = if changed == 1 {
                text.skill_version_change
            } else {
                text.skill_version_changes
            };
            fill(
                template,
                &[("version", &version), ("count", &changed.to_string())],
            )
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyResult {
    Installed,
    AlreadyInstalled,
    Updated,
}

impl CopyResult {
    pub fn as_str(self) -> &'static str {
        match self {
            CopyResult::Installed => "installed",
            CopyResult::AlreadyInstalled => "already-installed",
            CopyResult::Updated => "updated",
        }
    }
}

#[derive(Clone, Debug)]
pub struct CopyReport {
    pub kind: CopyKind,
    pub agents: Vec<Agent>,
    pub result: CopyResult,
    pub steps: Vec<Step>,
}

impl CopyReport {
    pub fn files(&self, actions: &[Action]) -> Vec<&str> {
        self.steps
            .iter()
            .filter(|step| actions.contains(&step.action))
            .map(|step| step.dest.as_str())
            .collect()
    }
}

#[derive(Clone, Debug)]
pub struct ProjectReport {
    pub path: PathBuf,
    pub version: String,
    pub copies: Vec<CopyReport>,
}

impl ProjectReport {
    /// Files that keep a local change.
    pub fn kept(&self) -> Vec<String> {
        self.collect(&[
            Action::KeepChanged,
            Action::KeepRemoved,
            Action::KeepUnmanaged,
        ])
    }

    /// Installed files the user deleted, which were not put back.
    pub fn deleted(&self) -> Vec<String> {
        self.collect(&[Action::KeepDeleted])
    }

    fn collect(&self, actions: &[Action]) -> Vec<String> {
        self.copies
            .iter()
            .flat_map(|copy| copy.files(actions))
            .map(str::to_owned)
            .collect()
    }
}

pub struct BulkUpdate {
    pub updated: Vec<ProjectReport>,
    pub failed: Vec<(PathBuf, SkillError)>,
    /// Pinned projects.
    pub skipped: Vec<PathBuf>,
    /// Projects with a copy from a newer package, left alone instead of downgraded.
    pub newer: Vec<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDiff {
    pub path: String,
    pub diff: String,
}

/// A copy whose writes stopped after `done` steps.
struct Interrupted {
    done: usize,
    error: SkillError,
}

/// Planned steps for one copy, with the packaged bytes each write needs.
struct Prepared {
    kind: CopyKind,
    marker: Option<Marker>,
    steps: Vec<Step>,
    contents: BTreeMap<String, Vec<u8>>,
}

pub struct SkillService<'a> {
    pub bundle: &'a Bundle,
    pub dir: &'a DataDir,
}

impl SkillService<'_> {
    /// Installs the copies `agents` need. A copy that already has a marker only gains the
    /// agent names, unless an earlier install of this version stopped part way: then the
    /// missing files are written too. A copy folder without a marker stops the whole install
    /// before any write.
    pub fn install(&self, project: &Path, agents: &[Agent]) -> Result<ProjectReport, SkillError> {
        let root = open(project)?;
        // An older copy beside one from a newer package would hold back the whole project, so
        // an older package installs nothing there, for any agent.
        for kind in CopyKind::ALL {
            if let Some(marker) = find_marker(&root, kind)? {
                if newer(&marker.version, &self.bundle.version) {
                    return Err(SkillError::Newer(root.path().to_path_buf()));
                }
            }
        }
        let mut existing = Vec::new();
        for kind in copies_for(agents) {
            let marker = find_marker(&root, kind)?;
            if marker.is_none() && root.is_dir(kind.dir()).map_err(SkillError::Io)? {
                return Err(SkillError::Unmanaged(native(root.path(), kind.dir())));
            }
            existing.push((kind, marker));
        }
        let mut prepared = Vec::new();
        for (kind, marker) in existing {
            prepared.push(match marker {
                Some(marker) if self.unfinished(&root, kind, &marker)? => {
                    self.prepare(&root, kind, Some(marker), &Force::Nothing)?
                }
                Some(marker) => Prepared {
                    kind,
                    marker: Some(marker),
                    steps: Vec::new(),
                    contents: BTreeMap::new(),
                },
                None => self.prepare(&root, kind, None, &Force::Nothing)?,
            });
        }
        let mut copies = Vec::new();
        for prepared in prepared {
            let kind = prepared.kind;
            let wanted = agents.iter().copied().filter(|agent| agent.copy() == kind);
            let (marker, result) = match &prepared.marker {
                Some(marker) => {
                    let mut marker = marker.clone();
                    marker.agents.extend(wanted);
                    marker.agents.sort();
                    marker.agents.dedup();
                    if prepared.steps.is_empty() {
                        (marker, CopyResult::AlreadyInstalled)
                    } else {
                        // Finishing an interrupted install of this same version.
                        let written = commit(&root, &prepared);
                        let done = written
                            .as_ref()
                            .err()
                            .map_or(prepared.steps.len(), |stopped| stopped.done);
                        let files = partial(&marker.files, &prepared.steps, done);
                        let marker = Marker { files, ..marker };
                        if let Err(stopped) = written {
                            write_marker(&root, kind, &marker)?;
                            return Err(stopped.error);
                        }
                        (marker, CopyResult::Installed)
                    }
                }
                None => {
                    let written = commit(&root, &prepared);
                    let done = written
                        .as_ref()
                        .err()
                        .map_or(prepared.steps.len(), |stopped| stopped.done);
                    let marker = Marker {
                        version: self.bundle.version.clone(),
                        commit: self.bundle.commit.clone(),
                        agents: wanted.collect(),
                        files: partial(&BTreeMap::new(), &prepared.steps, done),
                    };
                    if let Err(stopped) = written {
                        // Record what was written, so `skill update` can finish the copy.
                        write_marker(&root, kind, &marker)?;
                        let _ = self.remember(root.path());
                        return Err(stopped.error);
                    }
                    (marker, CopyResult::Installed)
                }
            };
            if prepared.marker.as_ref() != Some(&marker) {
                write_marker(&root, kind, &marker)?;
            }
            copies.push(CopyReport {
                kind,
                agents: marker.agents,
                result,
                steps: prepared.steps,
            });
        }
        self.remember(root.path())?;
        Ok(ProjectReport {
            path: root.path().to_path_buf(),
            version: self.bundle.version.clone(),
            copies,
        })
    }

    /// Updates every copy in `project`, pinned or not. A marker gets the new version only after
    /// every file of that copy was written; an interrupted copy keeps its old version and
    /// records only the finished steps. Refuses with `SkillError::Newer` when a copy comes from
    /// a newer package, whatever `force` says: going back is `downgrade`.
    pub fn update(&self, project: &Path, force: &Force) -> Result<ProjectReport, SkillError> {
        self.replace(project, force, false)
    }

    /// `update`, but copies from a newer package go back to this package's Skill too. Only
    /// ever aimed at one project; bulk updates never downgrade.
    pub fn downgrade(&self, project: &Path, force: &Force) -> Result<ProjectReport, SkillError> {
        self.replace(project, force, true)
    }

    fn replace(
        &self,
        project: &Path,
        force: &Force,
        downgrade: bool,
    ) -> Result<ProjectReport, SkillError> {
        let root = open(project)?;
        let mut prepared = Vec::new();
        for kind in CopyKind::ALL {
            if let Some(marker) = find_marker(&root, kind)? {
                if !downgrade && newer(&marker.version, &self.bundle.version) {
                    return Err(SkillError::Newer(root.path().to_path_buf()));
                }
                prepared.push(self.prepare(&root, kind, Some(marker), force)?);
            }
        }
        if prepared.is_empty() {
            return Err(SkillError::NotInstalled(root.path().to_path_buf()));
        }
        if let Force::Files(names) = force {
            for name in names {
                // A user's own file at a new destination is never managed, so never forced.
                let known = prepared.iter().any(|copy| {
                    copy.steps.iter().any(|step| {
                        plan::same_dest(&step.dest, name) && step.action != Action::KeepUnmanaged
                    })
                });
                if !known {
                    return Err(SkillError::UnknownFile(name.clone()));
                }
            }
        }
        let mut copies = Vec::new();
        for prepared in prepared {
            if let Err(stopped) = commit(&root, &prepared) {
                // Keep the old version so the copy still shows as updatable; finished steps
                // record their new hash, the rest keep the old one.
                if let Some(old) = &prepared.marker {
                    let files = if newer(&old.version, &self.bundle.version) {
                        // An interrupted downgrade keeps the newer package's hashes: the
                        // files already taken back show as changed under the newer package
                        // instead of as up to date, and another --downgrade still finishes.
                        old.files.clone()
                    } else {
                        partial(&old.files, &prepared.steps, stopped.done)
                    };
                    let marker = Marker {
                        files,
                        ..old.clone()
                    };
                    write_marker(&root, prepared.kind, &marker)?;
                }
                return Err(stopped.error);
            }
            let agents = prepared
                .marker
                .as_ref()
                .map(|marker| marker.agents.clone())
                .unwrap_or_default();
            let marker = Marker {
                version: self.bundle.version.clone(),
                commit: self.bundle.commit.clone(),
                agents: agents.clone(),
                files: plan::recorded(&prepared.steps),
            };
            write_marker(&root, prepared.kind, &marker)?;
            copies.push(CopyReport {
                kind: prepared.kind,
                agents,
                result: CopyResult::Updated,
                steps: prepared.steps,
            });
        }
        self.remember(root.path())?;
        Ok(ProjectReport {
            path: root.path().to_path_buf(),
            version: self.bundle.version.clone(),
            copies,
        })
    }

    /// `skill update --all`: every listed project except pinned ones. Projects with a copy from
    /// a newer package are left alone and listed in `newer`, not counted as failures.
    pub fn update_all(&self, force: &Force) -> BulkUpdate {
        let mut outcome = BulkUpdate {
            updated: Vec::new(),
            failed: Vec::new(),
            skipped: Vec::new(),
            newer: Vec::new(),
        };
        for entry in self.projects() {
            if entry.pinned {
                outcome.skipped.push(entry.path);
                continue;
            }
            match self.update(&entry.path, force) {
                Ok(report) => outcome.updated.push(report),
                Err(SkillError::Newer(_)) => outcome.newer.push(entry.path),
                Err(error) => outcome.failed.push((entry.path, error)),
            }
        }
        outcome
    }

    pub fn status(&self, project: &Path) -> Result<ProjectStatus, SkillError> {
        let root = open(project)?;
        let mut copies = Vec::new();
        for kind in CopyKind::ALL {
            let Some(marker) = find_marker(&root, kind)? else {
                continue;
            };
            let local = local_hashes(&root, marker.files.keys().map(String::as_str))?;
            let (changed, deleted) = plan::local_changes(&marker.files, &local);
            let update_available = newer(&self.bundle.version, &marker.version)
                || self.unfinished(&root, kind, &marker)?;
            copies.push(CopyStatus {
                kind,
                agents: marker.agents,
                update_available,
                newer_than_package: newer(&marker.version, &self.bundle.version),
                version: marker.version,
                commit: marker.commit,
                changed,
                deleted,
            });
        }
        if copies.is_empty() {
            return Err(SkillError::NotInstalled(root.path().to_path_buf()));
        }
        Ok(ProjectStatus {
            pinned: ProjectList::load(self.dir).is_pinned(root.path()),
            path: root.path().to_path_buf(),
            copies,
        })
    }

    pub fn statuses(&self) -> Vec<(PathBuf, Result<ProjectStatus, SkillError>)> {
        self.projects()
            .into_iter()
            .map(|entry| {
                let status = self.status(&entry.path);
                (entry.path, status)
            })
            .collect()
    }

    /// The project list, without folders that are gone or no longer hold a marker file. A
    /// folder that cannot be checked right now stays listed, with its pin, and its status
    /// reports the error.
    pub fn projects(&self) -> Vec<ProjectEntry> {
        let mut list = ProjectList::load(self.dir);
        let before = list.entries.len();
        list.entries.retain(|entry| {
            still_listed(&entry.path, |path| {
                fs::metadata(path).map(|metadata| metadata.is_file())
            })
        });
        if list.entries.len() != before {
            let _ = list.save(self.dir);
        }
        list.entries
    }

    pub fn set_pinned(&self, project: &Path, pinned: bool) -> Result<PathBuf, SkillError> {
        let root = open(project)?;
        if !has_copy(root.path()) {
            return Err(SkillError::NotInstalled(root.path().to_path_buf()));
        }
        let mut list = ProjectList::load(self.dir);
        list.set_pinned(root.path(), pinned);
        list.save(self.dir).map_err(SkillError::Io)?;
        Ok(root.path().to_path_buf())
    }

    /// Local changes compared with the packaged version. `file` also shows an unchanged file.
    pub fn diff(
        &self,
        project: &Path,
        file: Option<&str>,
    ) -> Result<(PathBuf, Vec<FileDiff>), SkillError> {
        let root = open(project)?;
        let mut diffs = Vec::new();
        let mut installed = false;
        let mut matched = false;
        for kind in CopyKind::ALL {
            let Some(marker) = find_marker(&root, kind)? else {
                continue;
            };
            installed = true;
            let sources: BTreeMap<String, String> = kind
                .entries(&self.bundle.files)
                .into_iter()
                .map(|entry| (entry.dest, entry.source))
                .collect();
            for (dest, before) in &marker.files {
                if file.is_some_and(|name| !plan::same_dest(name, dest)) {
                    continue;
                }
                matched = true;
                let Some(local) = root.read(dest).map_err(SkillError::Io)? else {
                    continue;
                };
                if file.is_none() && content_hash(&local) == *before {
                    continue;
                }
                let packaged = match sources.get(dest) {
                    Some(source) => self
                        .bundle
                        .read(source)
                        .map_err(|_| SkillError::Bundle(source.clone()))?,
                    None => Vec::new(),
                };
                let new_label = format!("{dest} (Skill {})", self.bundle.version);
                diffs.push(FileDiff {
                    path: dest.clone(),
                    diff: diff::unified(dest, &new_label, &local, &packaged),
                });
            }
        }
        if !installed {
            return Err(SkillError::NotInstalled(root.path().to_path_buf()));
        }
        if let (Some(name), false) = (file, matched) {
            return Err(SkillError::UnknownFile(name.to_owned()));
        }
        Ok((root.path().to_path_buf(), diffs))
    }

    fn prepare(
        &self,
        root: &ProjectRoot,
        kind: CopyKind,
        marker: Option<Marker>,
        force: &Force,
    ) -> Result<Prepared, SkillError> {
        let installed = marker
            .as_ref()
            .map(|marker| marker.files.clone())
            .unwrap_or_default();
        // Every packaged file is read and checked against its pin here, before any write. The
        // plan compares line-ending-neutral content hashes, the same kind the marker records.
        let mut entries = kind.entries(&self.bundle.files);
        let mut packaged = BTreeMap::new();
        for entry in &mut entries {
            let bytes = self
                .bundle
                .read(&entry.source)
                .map_err(|_| SkillError::Bundle(entry.source.clone()))?;
            entry.sha256 = content_hash(&bytes);
            packaged.insert(entry.dest.clone(), bytes);
        }
        let dests = installed
            .keys()
            .map(String::as_str)
            .chain(entries.iter().map(|entry| entry.dest.as_str()));
        let local = local_hashes(root, dests)?;
        let mut steps = plan::plan(&installed, &entries, &local, force);
        // Deletes run first, so a new file can take the place of a removed folder or the
        // reverse. `commit` runs the steps in this order and `partial` relies on it.
        steps.sort_by_key(|step| !step.action.deletes());
        let contents = steps
            .iter()
            .filter(|step| step.action.writes())
            .filter_map(|step| Some((step.dest.clone(), packaged.remove(&step.dest)?)))
            .collect();
        Ok(Prepared {
            kind,
            marker,
            steps,
            contents,
        })
    }

    /// True when `marker` is for the packaged version but a packaged file is neither listed
    /// nor on disk: an install that stopped part way, which `update` or `install` finishes. A
    /// user's own file at a packaged location is on disk, so it does not count.
    fn unfinished(
        &self,
        root: &ProjectRoot,
        kind: CopyKind,
        marker: &Marker,
    ) -> Result<bool, SkillError> {
        if marker.version != self.bundle.version {
            return Ok(false);
        }
        let listed: BTreeSet<String> = marker.files.keys().map(|dest| plan::fold(dest)).collect();
        let missing: Vec<String> = kind
            .entries(&self.bundle.files)
            .into_iter()
            .map(|entry| entry.dest)
            .filter(|dest| !listed.contains(&plan::fold(dest)))
            .collect();
        let present = local_hashes(root, missing.iter().map(String::as_str))?;
        Ok(present.len() < missing.len())
    }

    fn remember(&self, path: &Path) -> Result<(), SkillError> {
        let mut list = ProjectList::load(self.dir);
        if list.find(path).is_some() {
            return Ok(());
        }
        list.add(path);
        list.save(self.dir).map_err(SkillError::Io)
    }
}

fn open(project: &Path) -> Result<ProjectRoot, SkillError> {
    ProjectRoot::open(project).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            SkillError::Missing(project.to_path_buf())
        } else {
            SkillError::Io(error)
        }
    })
}

/// Runs the steps in their planned order, deletes first. On failure, reports how many steps
/// had finished.
fn commit(root: &ProjectRoot, prepared: &Prepared) -> Result<(), Interrupted> {
    for (done, step) in prepared.steps.iter().enumerate() {
        let result = if let Some(bytes) = prepared.contents.get(&step.dest) {
            root.write(&step.dest, bytes)
        } else if step.action.deletes() {
            root.remove(&step.dest)
                .map(|()| root.remove_empty_folders(&step.dest, prepared.kind.dir()))
        } else {
            Ok(())
        };
        if let Err(error) = result {
            return Err(Interrupted {
                done,
                error: SkillError::Io(error),
            });
        }
    }
    Ok(())
}

/// The marker's file list after only the first `done` steps ran: finished steps record their
/// new hash, the rest keep what `installed` recorded.
fn partial(
    installed: &BTreeMap<String, String>,
    steps: &[Step],
    done: usize,
) -> BTreeMap<String, String> {
    let mut files = plan::recorded(&steps[..done]);
    for step in &steps[done..] {
        let before = installed.get(&step.dest).or_else(|| {
            installed
                .iter()
                .find(|(dest, _)| plan::same_dest(dest, &step.dest))
                .map(|(_, hash)| hash)
        });
        if let Some(before) = before {
            files.insert(step.dest.clone(), before.clone());
        }
    }
    files
}

/// True when version `first` is newer than `second`. Unparsable versions compare as not newer.
fn newer(first: &str, second: &str) -> bool {
    matches!(
        (version_parts(first), version_parts(second)),
        (Some(first), Some(second)) if first > second
    )
}

fn find_marker(root: &ProjectRoot, kind: CopyKind) -> Result<Option<Marker>, SkillError> {
    let path = kind.marker_path();
    let Some(bytes) = root.read(&path).map_err(SkillError::Io)? else {
        return Ok(None);
    };
    serde_json::from_slice(&bytes)
        .ok()
        .and_then(|value| Marker::from_json(kind, &value))
        .map(Some)
        .ok_or_else(|| SkillError::Marker(native(root.path(), &path)))
}

fn write_marker(root: &ProjectRoot, kind: CopyKind, marker: &Marker) -> Result<(), SkillError> {
    let mut text = serde_json::to_string_pretty(&marker.to_json())
        .map_err(|error| SkillError::Io(io::Error::other(error)))?;
    text.push('\n');
    root.write(&kind.marker_path(), text.as_bytes())
        .map_err(SkillError::Io)
}

fn local_hashes<'a>(
    root: &ProjectRoot,
    dests: impl Iterator<Item = &'a str>,
) -> Result<BTreeMap<String, String>, SkillError> {
    let mut local = BTreeMap::new();
    for dest in dests {
        match root.hash(dest) {
            Ok(Some(hash)) => {
                local.insert(dest.to_owned(), hash);
            }
            // A folder where a file belongs holds no version of that file. If an earlier
            // delete does not empty it, the write that needs the place reports it.
            Ok(None) => {}
            Err(error) if error.kind() == io::ErrorKind::IsADirectory => {}
            Err(error) => return Err(SkillError::Io(error)),
        }
    }
    Ok(local)
}

fn has_copy(path: &Path) -> bool {
    CopyKind::ALL
        .iter()
        .any(|kind| native(path, &kind.marker_path()).is_file())
}

/// False only when every marker file is certainly gone: missing, or something other than a
/// file, on a drive or share that is reachable. `is_file` reports what is at a path. Any other
/// error (access denied, a share that is offline) keeps the entry, so a passing problem never
/// drops a project and its pin.
fn still_listed(path: &Path, is_file: impl Fn(&Path) -> io::Result<bool>) -> bool {
    for kind in CopyKind::ALL {
        match is_file(&native(path, &kind.marker_path())) {
            Ok(true) => return true,
            Ok(false) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) => {}
            Err(_) => return true,
        }
    }
    // A missing drive letter or an unreachable share also reads as "not found".
    let volume = path.ancestors().last().unwrap_or(path);
    is_file(volume).is_err()
}

fn native(root: &Path, relative: &str) -> PathBuf {
    root.join(relative.replace('/', "\\"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::TestDir;
    use crate::skill::testing::{TestBundle, TestProject};

    #[test]
    fn interrupted_case_only_renames_keep_the_installed_hash() {
        let installed = BTreeMap::from([("guides/Foo.md".to_owned(), "old".to_owned())]);
        let steps = [crate::skill::plan::Step {
            dest: "guides/foo.md".to_owned(),
            action: crate::skill::plan::Action::Update,
            source: Some("guides/foo.md".to_owned()),
            recorded: Some("new".to_owned()),
        }];
        assert_eq!(
            partial(&installed, &steps, 0),
            BTreeMap::from([("guides/foo.md".to_owned(), "old".to_owned())])
        );
    }

    fn status_with_changes(counts: &[usize]) -> ProjectStatus {
        let copies = counts
            .iter()
            .zip(CopyKind::ALL)
            .map(|(&count, kind)| CopyStatus {
                kind,
                agents: vec![Agent::Claude],
                version: "1.3.0".to_owned(),
                commit: String::new(),
                update_available: false,
                newer_than_package: false,
                changed: (0..count)
                    .map(|index| format!("guides/{index}.md"))
                    .collect(),
                deleted: Vec::new(),
            })
            .collect();
        ProjectStatus {
            path: PathBuf::from(r"C:\project"),
            pinned: false,
            copies,
        }
    }

    #[test]
    fn version_label_counts_changed_files_in_singular_and_plural() {
        let en = &crate::text::EN;
        assert_eq!(status_with_changes(&[0]).version_label(en), "1.3.0");
        assert_eq!(
            status_with_changes(&[1]).version_label(en),
            "1.3.0 (1 file keeps local changes)"
        );
        assert_eq!(
            status_with_changes(&[2]).version_label(en),
            "1.3.0 (2 files keep local changes)"
        );
        assert_eq!(
            status_with_changes(&[1, 1]).version_label(en),
            "1.3.0 (2 files keep local changes)"
        );
        assert_eq!(
            status_with_changes(&[1]).version_label(&crate::text::ZH),
            "1.3.0（1 個檔案保留本地修改）"
        );
    }

    const V1: [(&str, &str); 4] = [
        ("SKILL.md", "skill v1"),
        ("LICENSE", "license"),
        ("guides/a.md", "a v1"),
        ("commands/gputw-debug.md", "debug v1"),
    ];
    const V2: [(&str, &str); 4] = [
        ("SKILL.md", "skill v2"),
        ("LICENSE", "license"),
        ("guides/b.md", "b v2"),
        ("commands/gputw-debug.md", "debug v2"),
    ];

    struct Setup {
        data: TestDir,
        project: TestProject,
    }

    impl Setup {
        fn new() -> Self {
            Self {
                data: TestDir::create(),
                project: TestProject::create(),
            }
        }

        fn service<'a>(&'a self, bundle: &'a TestBundle) -> SkillService<'a> {
            SkillService {
                bundle: &bundle.bundle,
                dir: &self.data.dir,
            }
        }

        fn marker(&self, kind: CopyKind) -> Marker {
            let text = self.project.read(&kind.marker_path()).unwrap();
            Marker::from_json(kind, &serde_json::from_str(&text).unwrap()).unwrap()
        }
    }

    #[test]
    fn install_places_both_copies_and_claude_commands() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let report = setup
            .service(&v1)
            .install(&setup.project.path, &Agent::ALL)
            .unwrap();
        assert_eq!(report.copies.len(), 2);
        assert!(report
            .copies
            .iter()
            .all(|copy| copy.result == CopyResult::Installed));
        let project = &setup.project;
        assert_eq!(
            project.read(".claude/skills/gputw/SKILL.md").as_deref(),
            Some("skill v1")
        );
        assert_eq!(
            project.read(".claude/commands/gputw-debug.md").as_deref(),
            Some("debug v1")
        );
        assert_eq!(
            project.read(".agents/skills/gputw/guides/a.md").as_deref(),
            Some("a v1")
        );
        assert_eq!(project.read(".agents/commands/gputw-debug.md"), None);
        let claude = setup.marker(CopyKind::Claude);
        assert_eq!(claude.agents, [Agent::Claude]);
        assert!(claude.files.contains_key(".claude/commands/gputw-debug.md"));
        assert_eq!(
            setup.marker(CopyKind::Agents).agents,
            [Agent::Codex, Agent::Gemini]
        );
        let listed = setup.service(&v1).projects();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].path, report.path);
    }

    #[test]
    fn existing_folders_without_a_marker_are_never_touched() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        setup
            .project
            .write(".agents/skills/gputw/SKILL.md", "my own clone");
        let error = setup
            .service(&v1)
            .install(&setup.project.path, &Agent::ALL)
            .unwrap_err();
        assert!(matches!(error, SkillError::Unmanaged(_)));
        assert_eq!(setup.project.read(".claude/skills/gputw/SKILL.md"), None);
        assert_eq!(
            setup
                .project
                .read(".agents/skills/gputw/SKILL.md")
                .as_deref(),
            Some("my own clone")
        );
        assert!(setup.service(&v1).projects().is_empty());
    }

    #[test]
    fn installing_again_only_adds_agent_names() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let service = setup.service(&v1);
        service
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        setup
            .project
            .write(".agents/skills/gputw/SKILL.md", "edited");
        let again = service
            .install(&setup.project.path, &[Agent::Gemini])
            .unwrap();
        assert_eq!(again.copies[0].result, CopyResult::AlreadyInstalled);
        assert_eq!(
            setup.marker(CopyKind::Agents).agents,
            [Agent::Codex, Agent::Gemini]
        );
        assert_eq!(
            setup
                .project
                .read(".agents/skills/gputw/SKILL.md")
                .as_deref(),
            Some("edited")
        );
    }

    #[test]
    fn updates_keep_local_changes_and_deletions() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let v2 = TestBundle::create("1.4.0", &V2);
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Claude])
            .unwrap();
        let project = &setup.project;
        project.write(".claude/skills/gputw/SKILL.md", "my notes");
        fs::remove_file(project.file(".claude/commands/gputw-debug.md")).unwrap();
        project.write(".claude/skills/gputw/guides/mine.md", "user file");

        let status = setup.service(&v2).status(&project.path).unwrap();
        assert_eq!(status.state(), SkillState::UpdateAvailable);
        assert_eq!(status.copies[0].changed, [".claude/skills/gputw/SKILL.md"]);
        assert_eq!(
            status.copies[0].deleted,
            [".claude/commands/gputw-debug.md"]
        );

        let report = setup
            .service(&v2)
            .update(&project.path, &Force::Nothing)
            .unwrap();
        assert_eq!(report.kept(), [".claude/skills/gputw/SKILL.md"]);
        assert_eq!(report.deleted(), [".claude/commands/gputw-debug.md"]);
        assert_eq!(
            project.read(".claude/skills/gputw/SKILL.md").as_deref(),
            Some("my notes")
        );
        assert_eq!(project.read(".claude/commands/gputw-debug.md"), None);
        assert_eq!(
            project
                .read(".claude/skills/gputw/commands/gputw-debug.md")
                .as_deref(),
            Some("debug v2")
        );
        assert_eq!(project.read(".claude/skills/gputw/guides/a.md"), None);
        assert_eq!(
            project.read(".claude/skills/gputw/guides/b.md").as_deref(),
            Some("b v2")
        );
        assert_eq!(
            project
                .read(".claude/skills/gputw/guides/mine.md")
                .as_deref(),
            Some("user file")
        );

        let marker = setup.marker(CopyKind::Claude);
        assert_eq!(marker.version, "1.4.0");
        assert_eq!(
            marker.files[".claude/skills/gputw/SKILL.md"],
            content_hash(b"skill v1")
        );
        let after = setup.service(&v2).status(&project.path).unwrap();
        assert_eq!(after.state(), SkillState::LocalChanges);
        assert_eq!(
            after.version_label(&crate::text::EN),
            "1.4.0 (1 file keeps local changes)"
        );
    }

    #[test]
    fn force_overwrites_named_files_and_rejects_unknown_ones() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let v2 = TestBundle::create("1.4.0", &V2);
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        setup
            .project
            .write(".agents/skills/gputw/SKILL.md", "my notes");
        let unknown = Force::Files(["SKILL.md".to_owned()].into());
        assert!(matches!(
            setup.service(&v2).update(&setup.project.path, &unknown),
            Err(SkillError::UnknownFile(_))
        ));
        assert_eq!(setup.marker(CopyKind::Agents).version, "1.3.0");
        let named = Force::Files([".agents/skills/gputw/SKILL.md".to_owned()].into());
        let report = setup
            .service(&v2)
            .update(&setup.project.path, &named)
            .unwrap();
        assert!(report.kept().is_empty());
        assert_eq!(
            setup
                .project
                .read(".agents/skills/gputw/SKILL.md")
                .as_deref(),
            Some("skill v2")
        );
        let status = setup.service(&v2).status(&setup.project.path).unwrap();
        assert_eq!(status.state(), SkillState::Latest);
    }

    #[test]
    fn damaged_bundles_change_nothing() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let v2 = TestBundle::create("1.4.0", &V2);
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        fs::write(v2.bundle.root.join(r"guides\b.md"), "tampered").unwrap();
        assert!(matches!(
            setup.service(&v2).update(&setup.project.path, &Force::Nothing),
            Err(SkillError::Bundle(path)) if path == "guides/b.md"
        ));
        assert_eq!(
            setup
                .project
                .read(".agents/skills/gputw/SKILL.md")
                .as_deref(),
            Some("skill v1")
        );
        assert_eq!(setup.marker(CopyKind::Agents).version, "1.3.0");
    }

    #[test]
    fn pinned_projects_are_skipped_by_bulk_updates_only() {
        let setup = Setup::new();
        let other = TestProject::create();
        let v1 = TestBundle::create("1.3.0", &V1);
        let v2 = TestBundle::create("1.4.0", &V2);
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        setup
            .service(&v1)
            .install(&other.path, &[Agent::Codex])
            .unwrap();
        let pinned = setup
            .service(&v2)
            .set_pinned(&setup.project.path, true)
            .unwrap();
        let status = setup.service(&v2).status(&setup.project.path).unwrap();
        assert_eq!(status.state(), SkillState::Pinned);

        let bulk = setup.service(&v2).update_all(&Force::Nothing);
        assert_eq!(bulk.skipped, std::slice::from_ref(&pinned));
        assert_eq!(bulk.updated.len(), 1);
        assert!(bulk.failed.is_empty());
        assert_eq!(setup.marker(CopyKind::Agents).version, "1.3.0");

        setup
            .service(&v2)
            .update(&setup.project.path, &Force::Nothing)
            .unwrap();
        assert_eq!(setup.marker(CopyKind::Agents).version, "1.4.0");
        assert!(ProjectList::load(&setup.data.dir).is_pinned(&pinned));
    }

    #[test]
    fn listed_projects_without_a_marker_are_dropped_quietly() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        fs::remove_file(setup.project.file(&CopyKind::Agents.marker_path())).unwrap();
        assert!(setup.service(&v1).projects().is_empty());
        assert!(ProjectList::load(&setup.data.dir).entries.is_empty());
        assert!(matches!(
            setup.service(&v1).status(&setup.project.path),
            Err(SkillError::NotInstalled(_))
        ));
        assert!(matches!(
            setup.service(&v1).set_pinned(&setup.project.path, true),
            Err(SkillError::NotInstalled(_))
        ));
    }

    #[test]
    fn diffs_compare_local_changes_with_the_package() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        setup
            .project
            .write(".agents/skills/gputw/SKILL.md", "my notes\n");
        let (_, diffs) = setup.service(&v1).diff(&setup.project.path, None).unwrap();
        assert_eq!(diffs.len(), 1);
        assert_eq!(diffs[0].path, ".agents/skills/gputw/SKILL.md");
        assert!(diffs[0].diff.contains("-my notes\n+skill v1\n"));
        let (_, named) = setup
            .service(&v1)
            .diff(&setup.project.path, Some(".agents/skills/gputw/LICENSE"))
            .unwrap();
        assert_eq!(named[0].diff, "");
        assert!(matches!(
            setup
                .service(&v1)
                .diff(&setup.project.path, Some("LICENSE")),
            Err(SkillError::UnknownFile(_))
        ));
    }

    #[test]
    fn line_endings_do_not_count_as_local_changes() {
        let setup = Setup::new();
        let v1 = TestBundle::create(
            "1.3.0",
            &[("SKILL.md", "skill\nv1\n"), ("LICENSE", "license\n")],
        );
        let v2 = TestBundle::create(
            "1.4.0",
            &[("SKILL.md", "skill\nv2\n"), ("LICENSE", "license\n")],
        );
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        // What a teammate gets from git with core.autocrlf=true.
        setup
            .project
            .write(".agents/skills/gputw/SKILL.md", "skill\r\nv1\r\n");
        let status = setup.service(&v1).status(&setup.project.path).unwrap();
        assert_eq!(status.state(), SkillState::Latest);
        assert!(status.copies[0].changed.is_empty());
        let report = setup
            .service(&v2)
            .update(&setup.project.path, &Force::Nothing)
            .unwrap();
        assert_eq!(
            report.copies[0].files(&[Action::Update]),
            [".agents/skills/gputw/SKILL.md"]
        );
        assert!(report.kept().is_empty());
        assert_eq!(
            setup
                .project
                .read(".agents/skills/gputw/SKILL.md")
                .as_deref(),
            Some("skill\nv2\n")
        );
    }

    #[test]
    fn older_packages_never_downgrade_newer_copies() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let v2 = TestBundle::create("1.4.0", &V2);
        setup
            .service(&v2)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        let status = setup.service(&v1).status(&setup.project.path).unwrap();
        assert_eq!(status.state(), SkillState::NewerThanPackage);
        assert!(!status.copies[0].update_available);
        assert!(status.copies[0].newer_than_package);
        for force in [Force::Nothing, Force::All] {
            assert!(matches!(
                setup.service(&v1).update(&setup.project.path, &force),
                Err(SkillError::Newer(_))
            ));
            let bulk = setup.service(&v1).update_all(&force);
            assert!(bulk.updated.is_empty());
            assert!(bulk.failed.is_empty() && bulk.skipped.is_empty());
            assert_eq!(bulk.newer, std::slice::from_ref(&status.path));
        }
        assert_eq!(setup.marker(CopyKind::Agents).version, "1.4.0");
        assert_eq!(
            setup
                .project
                .read(".agents/skills/gputw/SKILL.md")
                .as_deref(),
            Some("skill v2")
        );
        setup
            .service(&v1)
            .downgrade(&setup.project.path, &Force::Nothing)
            .unwrap();
        assert_eq!(setup.marker(CopyKind::Agents).version, "1.3.0");
        let status = setup.service(&v1).status(&setup.project.path).unwrap();
        assert_eq!(status.state(), SkillState::Latest);
    }

    #[test]
    fn one_newer_copy_holds_back_the_whole_project() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let middle = TestBundle::create("1.3.5", &V1);
        let v2 = TestBundle::create("1.4.0", &V2);
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Claude])
            .unwrap();
        setup
            .service(&v2)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        let status = setup.service(&middle).status(&setup.project.path).unwrap();
        assert!(status.copies.iter().any(|copy| copy.update_available));
        assert_eq!(status.state(), SkillState::NewerThanPackage);
        assert!(matches!(
            setup
                .service(&middle)
                .update(&setup.project.path, &Force::All),
            Err(SkillError::Newer(_))
        ));
        assert_eq!(setup.marker(CopyKind::Claude).version, "1.3.0");
        assert_eq!(setup.marker(CopyKind::Agents).version, "1.4.0");

        setup
            .service(&middle)
            .set_pinned(&setup.project.path, true)
            .unwrap();
        let status = setup.service(&middle).status(&setup.project.path).unwrap();
        assert_eq!(status.state(), SkillState::Pinned);
        assert!(status.newer_than_package());
        let bulk = setup.service(&middle).update_all(&Force::Nothing);
        assert_eq!(bulk.skipped, std::slice::from_ref(&status.path));
        assert!(bulk.newer.is_empty() && bulk.updated.is_empty() && bulk.failed.is_empty());
    }

    #[test]
    fn older_packages_install_nothing_beside_newer_copies() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let v2 = TestBundle::create("1.4.0", &V2);
        setup
            .service(&v2)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        for agents in [&[Agent::Codex][..], &[Agent::Claude][..]] {
            assert!(matches!(
                setup.service(&v1).install(&setup.project.path, agents),
                Err(SkillError::Newer(_))
            ));
        }
        assert_eq!(setup.project.read(&CopyKind::Claude.marker_path()), None);
        assert_eq!(setup.marker(CopyKind::Agents).agents, [Agent::Codex]);
    }

    #[test]
    fn newer_copies_with_local_changes_stay_newer_than_package() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let v2 = TestBundle::create("1.4.0", &V2);
        setup
            .service(&v2)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        setup
            .project
            .write(".agents/skills/gputw/SKILL.md", "edited");
        let status = setup.service(&v1).status(&setup.project.path).unwrap();
        assert!(!status.copies[0].changed.is_empty());
        assert_eq!(status.state(), SkillState::NewerThanPackage);
    }

    #[test]
    fn interrupted_downgrades_never_look_up_to_date() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let v2 = TestBundle::create("1.4.0", &V2);
        setup
            .service(&v2)
            .install(&setup.project.path, &[Agent::Claude])
            .unwrap();
        // A file where the commands folder belongs: the last write of the downgrade fails.
        fs::remove_dir_all(setup.project.file(".claude/commands")).unwrap();
        setup.project.write(".claude/commands", "not a folder");
        assert!(matches!(
            setup
                .service(&v1)
                .downgrade(&setup.project.path, &Force::All),
            Err(SkillError::Io(_))
        ));
        assert_eq!(
            setup
                .project
                .read(".claude/skills/gputw/SKILL.md")
                .as_deref(),
            Some("skill v1")
        );
        assert_eq!(setup.marker(CopyKind::Claude).version, "1.4.0");
        let newer = setup.service(&v2).status(&setup.project.path).unwrap();
        assert_eq!(newer.state(), SkillState::LocalChanges);
        let older = setup.service(&v1).status(&setup.project.path).unwrap();
        assert_eq!(older.state(), SkillState::NewerThanPackage);

        fs::remove_file(setup.project.file(".claude/commands")).unwrap();
        setup
            .service(&v1)
            .downgrade(&setup.project.path, &Force::All)
            .unwrap();
        let done = setup.service(&v1).status(&setup.project.path).unwrap();
        assert_eq!(done.state(), SkillState::Latest);
        assert_eq!(
            setup
                .project
                .read(".claude/commands/gputw-debug.md")
                .as_deref(),
            Some("debug v1")
        );
    }

    #[test]
    fn interrupted_installs_record_what_was_written() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let service = setup.service(&v1);
        // A file where the commands folder belongs: the last write of the Claude copy fails.
        setup.project.write(".claude/commands", "not a folder");
        assert!(matches!(
            service.install(&setup.project.path, &[Agent::Claude]),
            Err(SkillError::Io(_))
        ));
        let marker = setup.marker(CopyKind::Claude);
        assert!(marker.files.contains_key(".claude/skills/gputw/SKILL.md"));
        assert!(!marker.files.contains_key(".claude/commands/gputw-debug.md"));
        assert_eq!(service.projects().len(), 1);

        fs::remove_file(setup.project.file(".claude/commands")).unwrap();
        let report = service
            .update(&setup.project.path, &Force::Nothing)
            .unwrap();
        assert_eq!(
            report.copies[0].files(&[Action::Install]),
            [".claude/commands/gputw-debug.md"]
        );
        assert_eq!(
            setup
                .project
                .read(".claude/commands/gputw-debug.md")
                .as_deref(),
            Some("debug v1")
        );
    }

    #[test]
    fn missing_folders_are_reported() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let missing = setup.project.path.join("missing");
        assert!(matches!(
            setup.service(&v1).install(&missing, &Agent::ALL),
            Err(SkillError::Missing(_))
        ));
    }

    #[test]
    fn case_only_renames_keep_the_file() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &[("SKILL.md", "skill"), ("guides/Foo.md", "foo")]);
        let v2 = TestBundle::create("1.4.0", &[("SKILL.md", "skill"), ("guides/foo.md", "foo")]);
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        let report = setup
            .service(&v2)
            .update(&setup.project.path, &Force::Nothing)
            .unwrap();
        assert!(report.copies[0]
            .files(&[Action::Remove, Action::ForceRemove])
            .is_empty());
        assert_eq!(
            setup
                .project
                .read(".agents/skills/gputw/guides/foo.md")
                .as_deref(),
            Some("foo")
        );
        let files: Vec<String> = setup.marker(CopyKind::Agents).files.into_keys().collect();
        assert_eq!(
            files,
            [
                ".agents/skills/gputw/SKILL.md",
                ".agents/skills/gputw/guides/foo.md"
            ]
        );
        let status = setup.service(&v2).status(&setup.project.path).unwrap();
        assert_eq!(status.state(), SkillState::Latest);
        assert!(status.copies[0].deleted.is_empty());
    }

    #[test]
    fn files_and_folders_can_swap_places_between_versions() {
        let setup = Setup::new();
        let v1 = TestBundle::create(
            "1.3.0",
            &[
                ("SKILL.md", "skill"),
                ("guides/extra", "file"),
                ("guides/sub/x.md", "x"),
            ],
        );
        let v2 = TestBundle::create(
            "1.4.0",
            &[
                ("SKILL.md", "skill"),
                ("guides/extra/y.md", "y"),
                ("guides/sub", "file"),
            ],
        );
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        setup
            .service(&v2)
            .update(&setup.project.path, &Force::Nothing)
            .unwrap();
        let project = &setup.project;
        assert_eq!(
            project
                .read(".agents/skills/gputw/guides/extra/y.md")
                .as_deref(),
            Some("y")
        );
        assert_eq!(
            project.read(".agents/skills/gputw/guides/sub").as_deref(),
            Some("file")
        );
        let marker = setup.marker(CopyKind::Agents);
        assert_eq!(marker.version, "1.4.0");
        assert!(marker.files.contains_key(".agents/skills/gputw/guides/sub"));
        assert!(!marker
            .files
            .contains_key(".agents/skills/gputw/guides/extra"));
    }

    #[test]
    fn interrupted_updates_record_deletes_that_ran() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let v2 = TestBundle::create("1.4.0", &V2);
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        // The new guide cannot be written, after guides/a.md was already deleted.
        setup
            .project
            .write(".agents/skills/gputw/guides/b.md/x", "blocks b.md");
        assert!(setup
            .service(&v2)
            .update(&setup.project.path, &Force::Nothing)
            .is_err());
        assert_eq!(setup.project.read(".agents/skills/gputw/guides/a.md"), None);
        let marker = setup.marker(CopyKind::Agents);
        assert_eq!(marker.version, "1.3.0");
        assert!(!marker
            .files
            .contains_key(".agents/skills/gputw/guides/a.md"));
    }

    #[test]
    fn interrupted_installs_show_as_updatable_and_install_finishes_them() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let service = setup.service(&v1);
        setup.project.write(".claude/commands", "not a folder");
        assert!(service
            .install(&setup.project.path, &[Agent::Claude])
            .is_err());
        let status = service.status(&setup.project.path).unwrap();
        assert_eq!(status.state(), SkillState::UpdateAvailable);
        assert!(status.copies[0].update_available);

        fs::remove_file(setup.project.file(".claude/commands")).unwrap();
        let report = service
            .install(&setup.project.path, &[Agent::Claude])
            .unwrap();
        assert_eq!(report.copies[0].result, CopyResult::Installed);
        assert_eq!(
            report.copies[0].files(&[Action::Install]),
            [".claude/commands/gputw-debug.md"]
        );
        assert_eq!(
            setup
                .project
                .read(".claude/commands/gputw-debug.md")
                .as_deref(),
            Some("debug v1")
        );
        let status = service.status(&setup.project.path).unwrap();
        assert_eq!(status.state(), SkillState::Latest);
    }

    #[test]
    fn user_files_at_new_destinations_do_not_look_unfinished() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let service = setup.service(&v1);
        setup
            .project
            .write(".claude/commands/gputw-debug.md", "my own command");
        let report = service
            .install(&setup.project.path, &[Agent::Claude])
            .unwrap();
        assert_eq!(report.kept(), [".claude/commands/gputw-debug.md"]);
        let status = service.status(&setup.project.path).unwrap();
        assert_eq!(status.state(), SkillState::Latest);
        let again = service
            .install(&setup.project.path, &[Agent::Claude])
            .unwrap();
        assert_eq!(again.copies[0].result, CopyResult::AlreadyInstalled);
    }

    #[test]
    fn listed_projects_stay_when_they_cannot_be_checked() {
        let gone = |path: &Path| -> io::Result<bool> {
            if path.parent().is_none() {
                Ok(false)
            } else {
                Err(io::ErrorKind::NotFound.into())
            }
        };
        let project = Path::new(r"C:\work\project");
        assert!(!still_listed(project, gone));
        assert!(still_listed(project, |path: &Path| {
            if path.parent().is_none() {
                Ok(false)
            } else {
                Err(io::ErrorKind::PermissionDenied.into())
            }
        }));
        // The whole drive or share is unavailable: an unplugged disk, a VPN that is down.
        assert!(still_listed(project, |_: &Path| -> io::Result<bool> {
            Err(io::ErrorKind::NotFound.into())
        }));
        assert!(still_listed(project, |path: &Path| Ok(path
            .parent()
            .is_some())));
    }

    #[test]
    fn projects_on_a_missing_drive_keep_their_pins() {
        let Some(drive) = (b'D'..=b'Z')
            .rev()
            .map(|letter| format!("{}:\\", letter as char))
            .find(|root| fs::metadata(root).is_err())
        else {
            return;
        };
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let path = PathBuf::from(&drive).join("project");
        let mut list = ProjectList::default();
        list.set_pinned(&path, true);
        list.save(&setup.data.dir).unwrap();
        let listed = setup.service(&v1).projects();
        assert_eq!(listed.len(), 1);
        assert!(listed[0].pinned);
        assert!(ProjectList::load(&setup.data.dir).is_pinned(&path));
    }
}
