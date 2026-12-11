//! The Skill files inside this package, as pinned in `upstream.json`.

use crate::sha256;
use crate::skill::layout::is_safe_component;
use serde_json::Value;
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;

const PINNED: &[u8] = include_bytes!("../../../upstream.json");
const FOLDERS: [&str; 4] = ["guides", "references", "scripts", "commands"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BundleFile {
    /// Relative to the package's `skill` folder, with forward slashes.
    pub path: String,
    /// Lowercase hexadecimal SHA-256.
    pub sha256: String,
}

#[derive(Clone, Debug)]
pub struct Bundle {
    pub version: String,
    pub commit: String,
    pub root: PathBuf,
    pub files: Vec<BundleFile>,
}

impl Bundle {
    pub fn from_manifest(manifest: &Value, root: PathBuf) -> io::Result<Self> {
        let skill = &manifest["skill"];
        let version = skill["version"]
            .as_str()
            .filter(|version| is_version(version))
            .ok_or_else(|| invalid("version"))?;
        let commit = skill["commit"]
            .as_str()
            .filter(|commit| is_commit(commit))
            .ok_or_else(|| invalid("commit"))?;
        let mut files = Vec::new();
        let mut seen = BTreeSet::new();
        for file in skill["files"].as_array().ok_or_else(|| invalid("files"))? {
            let path = file["path"]
                .as_str()
                .filter(|path| is_bundle_path(path))
                .ok_or_else(|| invalid("path"))?;
            let hash = file["sha256"]
                .as_str()
                .filter(|hash| {
                    hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
                .ok_or_else(|| invalid("sha256"))?;
            if !seen.insert(path.to_ascii_lowercase()) {
                return Err(invalid("path"));
            }
            files.push(BundleFile {
                path: path.to_owned(),
                sha256: hash.to_ascii_lowercase(),
            });
        }
        if !files.iter().any(|file| file.path == "SKILL.md") {
            return Err(invalid("SKILL.md"));
        }
        Ok(Self {
            version: version.to_owned(),
            commit: commit.to_owned(),
            root,
            files,
        })
    }

    /// The pins compiled into this executable, with files under `root`.
    pub fn pinned(root: PathBuf) -> io::Result<Self> {
        let manifest: Value = serde_json::from_slice(PINNED)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        Self::from_manifest(&manifest, root)
    }

    /// The `skill` folder next to the running executable.
    pub fn beside_exe() -> io::Result<Self> {
        let bundle = Self::pinned(env::current_exe()?.with_file_name("skill"))?;
        if !bundle.root.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                bundle.root.display().to_string(),
            ));
        }
        Ok(bundle)
    }

    pub fn file(&self, path: &str) -> Option<&BundleFile> {
        self.files.iter().find(|file| file.path == path)
    }

    /// Reads a packaged file and checks it against the pinned hash.
    pub fn read(&self, path: &str) -> io::Result<Vec<u8>> {
        let file = self
            .file(path)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, path.to_owned()))?;
        let bytes = fs::read(self.root.join(path.replace('/', "\\")))?;
        if sha256::hex_digest(&bytes) != file.sha256 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, path.to_owned()));
        }
        Ok(bytes)
    }
}

/// `SKILL.md`, `LICENSE`, or a plain path under `guides`, `references`, `scripts` or `commands`.
pub fn is_bundle_path(path: &str) -> bool {
    if path == "SKILL.md" || path == "LICENSE" {
        return true;
    }
    match path.split_once('/') {
        Some((folder, rest)) => FOLDERS.contains(&folder) && rest.split('/').all(is_safe_component),
        None => false,
    }
}

/// `major.minor.patch`, digits only. Comparing the arrays orders versions.
pub fn version_parts(text: &str) -> Option<[u64; 3]> {
    let parts: Vec<&str> = text.split('.').collect();
    let [major, minor, patch] = parts.as_slice() else {
        return None;
    };
    let number = |part: &str| -> Option<u64> {
        if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        part.parse().ok()
    };
    Some([number(major)?, number(minor)?, number(patch)?])
}

pub fn is_version(text: &str) -> bool {
    version_parts(text).is_some()
}

/// A full commit id: 40 lowercase hexadecimal characters.
pub fn is_commit(text: &str) -> bool {
    text.len() == 40
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn invalid(field: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("upstream.json has no valid skill {field}"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skill::testing::TestBundle;
    use serde_json::json;

    fn manifest(files: Value) -> Value {
        json!({ "skill": {
            "version": "1.3.0",
            "commit": "56d14a4102264d3906cb0d70b99b34b453a349a8",
            "files": files,
        }})
    }

    #[test]
    fn manifests_accept_only_skill_content() {
        let hash = "AB".repeat(32);
        let bundle = Bundle::from_manifest(
            &manifest(json!([
                { "path": "SKILL.md", "sha256": hash },
                { "path": "guides/lang-standards/python.md", "sha256": hash },
            ])),
            PathBuf::from(r"C:\pkg\skill"),
        )
        .unwrap();
        assert_eq!(bundle.version, "1.3.0");
        assert_eq!(bundle.files[1].sha256, "ab".repeat(32));
        for path in [
            "mcp/package.json",
            ".github/workflows/validate.yml",
            "guides/../x",
            "README.md",
            "guides/",
        ] {
            let files =
                json!([{ "path": "SKILL.md", "sha256": hash }, { "path": path, "sha256": hash }]);
            assert!(
                Bundle::from_manifest(&manifest(files), PathBuf::new()).is_err(),
                "{path}"
            );
        }
        let without_skill = json!([{ "path": "LICENSE", "sha256": hash }]);
        assert!(Bundle::from_manifest(&manifest(without_skill), PathBuf::new()).is_err());
    }

    #[test]
    fn pinned_manifest_lists_the_skill() {
        let bundle = Bundle::pinned(PathBuf::new()).unwrap();
        assert!(bundle.file("SKILL.md").is_some());
        assert!(bundle.file("LICENSE").is_some());
        assert!(bundle.files.iter().all(|file| is_bundle_path(&file.path)));
    }

    #[test]
    fn reading_checks_the_pinned_hash() {
        let test = TestBundle::create("1.3.0", &[("SKILL.md", "skill"), ("guides/a.md", "a")]);
        assert_eq!(test.bundle.read("guides/a.md").unwrap(), b"a");
        fs::write(test.bundle.root.join(r"guides\a.md"), "tampered").unwrap();
        assert_eq!(
            test.bundle.read("guides/a.md").unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(
            test.bundle.read("guides/missing.md").unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
    }
}
