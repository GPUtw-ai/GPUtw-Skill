//! Reads and writes inside one project folder. Refuses symbolic links and junctions.

use crate::sha256;
use crate::text::{fill, t};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const FORBIDDEN: &str = "\\:*?\"<>|";

pub struct ProjectRoot {
    root: PathBuf,
}

impl ProjectRoot {
    pub fn open(path: &Path) -> io::Result<Self> {
        let canonical = fs::canonicalize(path)?;
        if !canonical.is_dir() {
            return Err(not_a_folder(path));
        }
        Ok(Self {
            root: plain(&canonical),
        })
    }

    pub fn path(&self) -> &Path {
        &self.root
    }

    /// The full path of `relative`, after checking that no existing part of it is a link.
    pub fn resolve(&self, relative: &str) -> io::Result<PathBuf> {
        let mut path = self.root.clone();
        let mut exists = true;
        for part in components(relative)? {
            path.push(part);
            if exists {
                exists = inspect(&path)?.is_some();
            }
        }
        Ok(path)
    }

    pub fn read(&self, relative: &str) -> io::Result<Option<Vec<u8>>> {
        let path = self.resolve(relative)?;
        match inspect(&path)? {
            None => Ok(None),
            Some(metadata) if metadata.is_file() => fs::read(&path).map(Some),
            Some(_) => Err(not_a_file(&path)),
        }
    }

    /// `content_hash` of a file, or `None` when it does not exist.
    pub fn hash(&self, relative: &str) -> io::Result<Option<String>> {
        Ok(self.read(relative)?.map(|bytes| content_hash(&bytes)))
    }

    pub fn is_dir(&self, relative: &str) -> io::Result<bool> {
        let path = self.resolve(relative)?;
        Ok(inspect(&path)?.is_some_and(|metadata| metadata.is_dir()))
    }

    /// Creates missing folders one at a time, then replaces the file through a temporary file.
    pub fn write(&self, relative: &str, bytes: &[u8]) -> io::Result<()> {
        let parts = components(relative)?;
        let Some((name, folders)) = parts.split_last() else {
            return Err(invalid(relative));
        };
        let mut folder = self.root.clone();
        for part in folders {
            folder.push(part);
            if inspect(&folder)?.is_none() {
                if let Err(error) = fs::create_dir(&folder) {
                    if error.kind() != io::ErrorKind::AlreadyExists {
                        return Err(error);
                    }
                }
            }
            if !inspect(&folder)?.is_some_and(|metadata| metadata.is_dir()) {
                return Err(not_a_folder(&folder));
            }
        }
        let target = folder.join(name);
        if inspect(&target)?.is_some_and(|metadata| !metadata.is_file()) {
            return Err(not_a_file(&target));
        }
        // `create_new` fails when anything, a planted link included, already has the name,
        // so the temporary file is never opened through a link.
        let mut attempt = 0u32;
        let (temporary, mut file) = loop {
            let temporary = folder.join(format!(".{name}.{}.{attempt}.tmp", std::process::id()));
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temporary)
            {
                Ok(file) => break (temporary, file),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists && attempt < 100 => {
                    attempt += 1;
                }
                Err(error) => return Err(error),
            }
        };
        let written = file.write_all(bytes).and_then(|()| file.sync_all());
        drop(file);
        written
            .and_then(|()| fs::rename(&temporary, &target))
            .inspect_err(|_| {
                let _ = fs::remove_file(&temporary);
            })
    }

    pub fn remove(&self, relative: &str) -> io::Result<()> {
        let path = self.resolve(relative)?;
        match inspect(&path)? {
            None => Ok(()),
            Some(metadata) if metadata.is_file() => fs::remove_file(&path),
            Some(_) => Err(not_a_file(&path)),
        }
    }

    /// Removes the folders that held `relative` once they are empty, deepest first, staying
    /// inside `base`. A newer Skill can then put a file where a folder was. Best effort: a
    /// folder that cannot be removed makes the later write report the problem.
    pub fn remove_empty_folders(&self, relative: &str, base: &str) {
        let Some(rest) = relative
            .strip_prefix(base)
            .and_then(|rest| rest.strip_prefix('/'))
        else {
            return;
        };
        let Ok(mut parts) = components(rest) else {
            return;
        };
        parts.pop();
        while !parts.is_empty() {
            let Ok(folder) = self.resolve(&format!("{base}/{}", parts.join("/"))) else {
                return;
            };
            let empty = matches!(inspect(&folder), Ok(Some(metadata)) if metadata.is_dir())
                && fs::read_dir(&folder).is_ok_and(|mut items| items.next().is_none());
            if !empty || fs::remove_dir(&folder).is_err() {
                return;
            }
            parts.pop();
        }
    }
}

/// Lowercase SHA-256 with every CRLF read as LF. Git for Windows (`core.autocrlf`) turns the
/// packaged LF files into CRLF when a teammate checks out a committed Skill copy; that is not a
/// local change.
pub fn content_hash(bytes: &[u8]) -> String {
    let mut normalized = Vec::with_capacity(bytes.len());
    for (index, &byte) in bytes.iter().enumerate() {
        if !(byte == b'\r' && bytes.get(index + 1) == Some(&b'\n')) {
            normalized.push(byte);
        }
    }
    sha256::hex_digest(&normalized)
}

/// Removes the `\\?\` prefix that `canonicalize` adds, keeping UNC paths valid.
pub fn plain(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    match text.strip_prefix(r"\\?\") {
        Some(rest) => PathBuf::from(rest),
        None => path.to_path_buf(),
    }
}

fn components(relative: &str) -> io::Result<Vec<&str>> {
    let parts: Vec<&str> = relative.split('/').collect();
    let valid = parts.iter().all(|part| {
        !part.is_empty()
            && *part != "."
            && *part != ".."
            && !part.ends_with('.')
            && !part.ends_with(' ')
            && part
                .chars()
                .all(|character| !character.is_control() && !FORBIDDEN.contains(character))
    });
    if valid {
        Ok(parts)
    } else {
        Err(invalid(relative))
    }
}

/// `None` when missing (also below a file, where a folder was expected); an error for a
/// symbolic link or junction. On Windows `is_symlink` is true for every name-surrogate reparse
/// point, which covers both, while cloud-file placeholders and other reparse points that are
/// not links stay readable.
fn inspect(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            fill(
                t().skill_link_refused,
                &[("path", &path.display().to_string())],
            ),
        )),
        Ok(metadata) => Ok(Some(metadata)),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

fn invalid(relative: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        fill(t().skill_invalid_path, &[("path", relative)]),
    )
}

fn not_a_file(path: &Path) -> io::Error {
    explained(io::ErrorKind::IsADirectory, t().skill_not_a_file, path)
}

fn not_a_folder(path: &Path) -> io::Error {
    explained(io::ErrorKind::NotADirectory, t().skill_not_a_folder, path)
}

fn explained(kind: io::ErrorKind, template: &str, path: &Path) -> io::Error {
    io::Error::new(
        kind,
        fill(template, &[("path", &path.display().to_string())]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skill::testing::TestProject;
    use std::process::Command;

    #[test]
    fn files_are_written_read_hashed_and_removed() {
        let project = TestProject::create();
        let root = ProjectRoot::open(&project.path).unwrap();
        assert!(!root.path().to_string_lossy().starts_with(r"\\?\"));
        root.write(".claude/skills/gputw/guides/a.md", b"one")
            .unwrap();
        let taken = format!(
            ".claude/skills/gputw/guides/.a.md.{}.0.tmp",
            std::process::id()
        );
        project.write(&taken, "already here");
        root.write(".claude/skills/gputw/guides/a.md", b"two")
            .unwrap();
        assert_eq!(project.read(&taken).as_deref(), Some("already here"));
        fs::remove_file(project.file(&taken)).unwrap();
        assert_eq!(
            project.read(".claude/skills/gputw/guides/a.md").as_deref(),
            Some("two")
        );
        assert_eq!(
            root.hash(".claude/skills/gputw/guides/a.md").unwrap(),
            Some(sha256::hex_digest(b"two"))
        );
        assert_eq!(content_hash(b"a\r\nb\r\n"), content_hash(b"a\nb\n"));
        assert_eq!(content_hash(b"a\nb\n"), sha256::hex_digest(b"a\nb\n"));
        assert_ne!(content_hash(b"a\rb"), content_hash(b"ab"));
        root.write(".claude/skills/gputw/guides/a.md", b"two\r\n")
            .unwrap();
        assert_eq!(
            root.hash(".claude/skills/gputw/guides/a.md").unwrap(),
            Some(content_hash(b"two\n"))
        );
        assert!(root.is_dir(".claude/skills/gputw").unwrap());
        let names: Vec<String> = fs::read_dir(project.file(".claude/skills/gputw/guides"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["a.md"]);
        root.remove(".claude/skills/gputw/guides/a.md").unwrap();
        assert_eq!(root.read(".claude/skills/gputw/guides/a.md").unwrap(), None);
        root.remove(".claude/skills/gputw/guides/a.md").unwrap();
    }

    #[test]
    fn traversal_and_device_paths_are_refused() {
        let project = TestProject::create();
        let root = ProjectRoot::open(&project.path).unwrap();
        for relative in [
            "../x.md",
            "a/../../x.md",
            "a//b",
            "C:/x",
            "a\\b",
            "",
            "a/b.",
        ] {
            assert!(root.write(relative, b"x").is_err(), "{relative}");
        }
    }

    #[test]
    fn junctions_are_never_followed() {
        let project = TestProject::create();
        let outside = TestProject::create();
        let status = Command::new("cmd")
            .args(["/D", "/C", "mklink", "/J"])
            .arg(project.file(".claude"))
            .arg(&outside.path)
            .output()
            .unwrap()
            .status;
        assert!(status.success());
        let root = ProjectRoot::open(&project.path).unwrap();
        let error = root
            .write(".claude/skills/gputw/SKILL.md", b"x")
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert!(root.hash(".claude/skills/gputw/SKILL.md").is_err());
        assert_eq!(fs::read_dir(&outside.path).unwrap().count(), 0);
        fs::remove_dir(project.file(".claude")).unwrap();
    }

    #[test]
    fn unc_prefixes_are_kept_valid() {
        assert_eq!(plain(Path::new(r"\\?\C:\work")), Path::new(r"C:\work"));
        assert_eq!(
            plain(Path::new(r"\\?\UNC\server\share\work")),
            Path::new(r"\\server\share\work")
        );
    }

    #[test]
    fn path_errors_are_explained() {
        let project = TestProject::create();
        let root = ProjectRoot::open(&project.path).unwrap();
        let text = t();
        let shown =
            |template: &str, path: &Path| fill(template, &[("path", &path.display().to_string())]);
        project.write(".claude/skills", "a file where a folder belongs");
        let error = root
            .write(".claude/skills/gputw/SKILL.md", b"x")
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotADirectory);
        assert_eq!(
            error.to_string(),
            shown(
                text.skill_not_a_folder,
                &root.path().join(r".claude\skills")
            )
        );
        fs::create_dir_all(project.file(".agents/skills/gputw/SKILL.md")).unwrap();
        let error = root.read(".agents/skills/gputw/SKILL.md").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::IsADirectory);
        assert_eq!(
            error.to_string(),
            shown(
                text.skill_not_a_file,
                &root.path().join(r".agents\skills\gputw\SKILL.md")
            )
        );
        let error = root.write("../x.md", b"x").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(
            error.to_string(),
            fill(text.skill_invalid_path, &[("path", "../x.md")])
        );
        let file = project.file(".claude/skills");
        let error = ProjectRoot::open(&file).err().unwrap();
        assert_eq!(error.to_string(), shown(text.skill_not_a_folder, &file));
    }
}
