//! Skill bundles and project folders on disk, for tests.

use crate::data::TestDir;
use crate::sha256;
use crate::skill::bundle::{Bundle, BundleFile};
use std::fs;
use std::path::PathBuf;

pub struct TestBundle {
    pub dir: TestDir,
    pub bundle: Bundle,
}

impl TestBundle {
    /// Writes `files` (path, content) under a temporary `skill` folder. The commit is
    /// derived from the version, so two versions never share one.
    pub fn create(version: &str, files: &[(&str, &str)]) -> Self {
        let dir = TestDir::create();
        let root = dir.dir.root().join("skill");
        let mut list = Vec::new();
        for (path, content) in files {
            let target = root.join(path.replace('/', "\\"));
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(&target, content).unwrap();
            list.push(BundleFile {
                path: (*path).to_owned(),
                sha256: sha256::hex_digest(content.as_bytes()),
            });
        }
        let bundle = Bundle {
            version: version.to_owned(),
            commit: format!("{:0>40}", version.replace('.', "")),
            root,
            files: list,
        };
        Self { dir, bundle }
    }
}

/// An empty project folder that is deleted with the returned guard.
pub struct TestProject {
    _dir: TestDir,
    pub path: PathBuf,
}

impl TestProject {
    pub fn create() -> Self {
        let dir = TestDir::create();
        let path = dir.dir.root().to_path_buf();
        fs::create_dir_all(&path).unwrap();
        Self { _dir: dir, path }
    }

    pub fn file(&self, relative: &str) -> PathBuf {
        self.path.join(relative.replace('/', "\\"))
    }

    pub fn read(&self, relative: &str) -> Option<String> {
        fs::read_to_string(self.file(relative)).ok()
    }

    pub fn write(&self, relative: &str, content: &str) {
        let path = self.file(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
}
