//! Asks GPUtw whether a key is accepted.

use crate::http;
use crate::keys::secret::Secret;
use crate::keys::store::Verdict;
use std::io;

pub const API_HOST: &str = "api.gputw.ai";
pub const AUTH_PATH: &str = "/api/auth/me";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    Valid,
    /// HTTP 401. The reason is unknown, so this is never reported as an expired key.
    Rejected,
    /// HTTP 403: the key works but lacks a scope.
    Forbidden,
    /// Any other status or a network error. The previous result stays.
    Unreachable,
}

impl Probe {
    pub fn verdict(self) -> Option<Verdict> {
        match self {
            Probe::Valid => Some(Verdict::Valid),
            Probe::Rejected => Some(Verdict::Rejected),
            Probe::Forbidden => Some(Verdict::Forbidden),
            Probe::Unreachable => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Probe::Valid => "valid",
            Probe::Rejected => "rejected",
            Probe::Forbidden => "forbidden",
            Probe::Unreachable => "unreachable",
        }
    }
}

pub fn classify(status: io::Result<u32>) -> Probe {
    match status {
        Ok(200..=299) => Probe::Valid,
        Ok(401) => Probe::Rejected,
        Ok(403) => Probe::Forbidden,
        _ => Probe::Unreachable,
    }
}

pub trait Prober {
    fn probe(&self, secret: &Secret) -> Probe;
}

pub struct GpuTwProber;

impl Prober for GpuTwProber {
    fn probe(&self, secret: &Secret) -> Probe {
        classify(http::get(API_HOST, AUTH_PATH, Some(secret)).map(|response| response.status))
    }
}

#[cfg(test)]
pub struct FixedProber {
    pub result: std::cell::Cell<Probe>,
    pub calls: std::cell::Cell<u32>,
}

#[cfg(test)]
impl FixedProber {
    pub fn returning(result: Probe) -> Self {
        Self {
            result: std::cell::Cell::new(result),
            calls: std::cell::Cell::new(0),
        }
    }
}

#[cfg(test)]
impl Prober for FixedProber {
    fn probe(&self, _secret: &Secret) -> Probe {
        self.calls.set(self.calls.get() + 1);
        self.result.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_map_to_probe_results() {
        assert_eq!(classify(Ok(200)), Probe::Valid);
        assert_eq!(classify(Ok(204)), Probe::Valid);
        assert_eq!(classify(Ok(401)), Probe::Rejected);
        assert_eq!(classify(Ok(403)), Probe::Forbidden);
        for status in [302, 404, 429, 500, 503] {
            assert_eq!(classify(Ok(status)), Probe::Unreachable, "{status}");
        }
        assert_eq!(
            classify(Err(io::Error::other("offline"))),
            Probe::Unreachable
        );
    }

    #[test]
    fn only_answers_from_gputw_change_the_stored_verdict() {
        assert_eq!(Probe::Rejected.verdict(), Some(Verdict::Rejected));
        assert_eq!(Probe::Unreachable.verdict(), None);
    }
}
