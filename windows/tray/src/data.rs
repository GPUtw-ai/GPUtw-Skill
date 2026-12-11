//! Files under `%LOCALAPPDATA%\GPUtw-MCP`, replaced through a temporary file.

use crate::instance;
use serde_json::Value;
use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

const MAX_FILE: u64 = 1_048_576;

#[derive(Clone, Debug)]
pub struct DataDir {
    root: PathBuf,
}

impl DataDir {
    pub fn at(root: PathBuf) -> Self {
        Self { root }
    }

    /// Test groups get their own subfolder and never touch the interactive user's files.
    pub fn for_instance(local_app_data: &Path, instance: Option<&str>) -> Self {
        let root = local_app_data.join("GPUtw-MCP");
        Self::at(match instance {
            Some(name) => root.join(name),
            None => root,
        })
    }

    pub fn user() -> io::Result<Self> {
        let base = env::var_os("LOCALAPPDATA")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "LOCALAPPDATA is not set"))?;
        Ok(Self::for_instance(&base, instance::current()?.as_deref()))
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn read_json(&self, file: &str) -> Option<Value> {
        let mut bytes = Vec::new();
        fs::File::open(self.root.join(file))
            .ok()?
            .take(MAX_FILE + 1)
            .read_to_end(&mut bytes)
            .ok()?;
        if bytes.len() as u64 > MAX_FILE {
            return None;
        }
        serde_json::from_slice(&bytes).ok()
    }

    /// Replaces `file`. A file that exists but cannot be read or parsed is first copied to
    /// `<file>.bad`, and the write is refused when that copy fails.
    pub fn write_json(&self, file: &str, value: &Value) -> io::Result<()> {
        fs::create_dir_all(&self.root)?;
        let target = self.root.join(file);
        if target.exists() && self.read_json(file).is_none() {
            fs::copy(&target, self.root.join(format!("{file}.bad")))?;
        }
        let temporary = self.root.join(format!("{file}.{}.tmp", std::process::id()));
        write_synced(&temporary, value.to_string().as_bytes())
            .and_then(|()| fs::rename(&temporary, &target))
            .inspect_err(|_| {
                let _ = fs::remove_file(&temporary);
            })
    }
}

/// Writes and flushes to disk, so a crash after the rename cannot leave an empty file.
fn write_synced(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = fs::File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(test)]
pub struct TestDir {
    pub dir: DataDir,
}

#[cfg(test)]
impl TestDir {
    pub fn create() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let name = format!(
            "gputw-mcp-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        Self {
            dir: DataDir::at(env::temp_dir().join(name)),
        }
    }
}

#[cfg(test)]
impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.dir.root());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn instance_data_lives_in_a_subfolder() {
        let base = Path::new(r"C:\Users\me\AppData\Local");
        assert_eq!(
            DataDir::for_instance(base, None).root(),
            Path::new(r"C:\Users\me\AppData\Local\GPUtw-MCP")
        );
        assert_eq!(
            DataDir::for_instance(base, Some("test-1")).root(),
            Path::new(r"C:\Users\me\AppData\Local\GPUtw-MCP\test-1")
        );
    }

    #[test]
    fn json_round_trips_without_leaving_temporary_files() {
        let test = TestDir::create();
        test.dir.write_json("keys.json", &json!({"a": 1})).unwrap();
        test.dir.write_json("keys.json", &json!({"a": 2})).unwrap();
        assert_eq!(test.dir.read_json("keys.json"), Some(json!({"a": 2})));
        let names: Vec<String> = fs::read_dir(test.dir.root())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["keys.json"]);
    }

    #[test]
    fn an_unreadable_file_is_kept_before_it_is_replaced() {
        let test = TestDir::create();
        fs::create_dir_all(test.dir.root()).unwrap();
        fs::write(test.dir.root().join("keys.json"), "{broken").unwrap();
        test.dir.write_json("keys.json", &json!({"a": 1})).unwrap();
        assert_eq!(test.dir.read_json("keys.json"), Some(json!({"a": 1})));
        assert_eq!(
            fs::read_to_string(test.dir.root().join("keys.json.bad")).unwrap(),
            "{broken"
        );
        test.dir.write_json("keys.json", &json!({"a": 2})).unwrap();
        assert_eq!(
            fs::read_to_string(test.dir.root().join("keys.json.bad")).unwrap(),
            "{broken"
        );
    }

    #[test]
    fn missing_invalid_or_oversized_files_read_as_none() {
        let test = TestDir::create();
        assert_eq!(test.dir.read_json("keys.json"), None);
        fs::create_dir_all(test.dir.root()).unwrap();
        fs::write(test.dir.root().join("bad.json"), "{").unwrap();
        assert_eq!(test.dir.read_json("bad.json"), None);
        let large = format!("\"{}\"", "a".repeat(MAX_FILE as usize));
        fs::write(test.dir.root().join("large.json"), large).unwrap();
        assert_eq!(test.dir.read_json("large.json"), None);
    }
}
