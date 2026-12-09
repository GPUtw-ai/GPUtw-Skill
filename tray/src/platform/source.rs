//! Reads the two status documents from the fixed GPUtw API host.

use super::feed::{self, ANNOUNCEMENTS_PATH, UPTIME_PATH};
use super::watch::Snapshot;
use crate::http;
use crate::keys::probe::API_HOST;
use serde_json::Value;

pub trait StatusSource {
    /// The JSON document at `path` on the GPUtw API host, or `None` on any failure.
    fn get(&self, path: &str) -> Option<Value>;
}

/// HTTPS only, no redirects, no cookies and no key: see `http::get`.
pub struct GpuTwStatus;

impl StatusSource for GpuTwStatus {
    fn get(&self, path: &str) -> Option<Value> {
        let response = http::get(API_HOST, path, None).ok()?;
        if response.status != 200 {
            return None;
        }
        serde_json::from_slice(&response.body).ok()
    }
}

/// Each document is read on its own, so one failing leaves the other usable.
pub fn snapshot(source: &dyn StatusSource) -> Snapshot {
    Snapshot {
        announcements: source
            .get(ANNOUNCEMENTS_PATH)
            .as_ref()
            .and_then(feed::announcements),
        uptime: source.get(UPTIME_PATH).as_ref().and_then(feed::uptime),
    }
}

#[cfg(test)]
#[derive(Default)]
pub struct FakeSource {
    pub documents: std::collections::HashMap<&'static str, Value>,
    pub requests: std::cell::RefCell<Vec<String>>,
}

#[cfg(test)]
impl FakeSource {
    pub fn with(mut self, path: &'static str, document: Value) -> Self {
        self.documents.insert(path, document);
        self
    }
}

#[cfg(test)]
impl StatusSource for FakeSource {
    fn get(&self, path: &str) -> Option<Value> {
        self.requests.borrow_mut().push(path.to_owned());
        self.documents.get(path).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::Level;
    use serde_json::json;

    #[test]
    fn each_document_is_read_on_its_own() {
        let source = FakeSource::default().with(
            UPTIME_PATH,
            json!({ "success": true, "data": { "overall": { "state": "degraded" } } }),
        );
        let snapshot = snapshot(&source);
        assert_eq!(snapshot.announcements, None);
        assert_eq!(
            snapshot.uptime.and_then(|uptime| uptime.overall),
            Some(Level::Degraded)
        );
        assert_eq!(
            *source.requests.borrow(),
            vec![ANNOUNCEMENTS_PATH, UPTIME_PATH]
        );
    }

    #[test]
    fn malformed_documents_read_as_missing() {
        let source = FakeSource::default()
            .with(
                ANNOUNCEMENTS_PATH,
                json!({ "success": true, "data": { "active": "none" } }),
            )
            .with(UPTIME_PATH, json!({ "success": false }));
        assert_eq!(snapshot(&source), Snapshot::default());
    }
}
