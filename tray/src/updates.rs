use crate::tray::wide;
use serde_json::{json, Value};
use std::env;
use std::ffi::c_void;
use std::fmt;
use std::fs;
use std::io::{self, Read};
use std::mem::size_of;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::time::{SystemTime, UNIX_EPOCH};
use windows_sys::Win32::Networking::WinHttp::*;

pub const RELEASE_URL: &str = "https://github.com/GPUtw-ai/GPUtw-Skill/releases";
pub const TIMER_INTERVAL_MS: u32 = 60 * 60 * 1_000;
const CACHE_INTERVAL: u64 = 24 * 60 * 60;
const MAX_RESPONSE: usize = 1_048_576;
const NETWORK_TIMEOUT_MS: i32 = 5_000;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Version(u32, u32, u32);

impl Version {
    fn parse(text: &str) -> Option<Self> {
        let text = text.strip_prefix('v').unwrap_or(text);
        let (version, build) = text.split_once('+').unwrap_or((text, ""));
        if text.contains('+')
            && build.split('.').any(|part| {
                part.is_empty()
                    || !part
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            })
        {
            return None;
        }

        let mut components = version.split('.');
        let mut parse_component = || {
            let component = components.next()?;
            if component.is_empty()
                || (component.len() > 1 && component.starts_with('0'))
                || !component.bytes().all(|byte| byte.is_ascii_digit())
            {
                return None;
            }
            component.parse::<u32>().ok()
        };
        let version = Self(parse_component()?, parse_component()?, parse_component()?);
        components.next().is_none().then_some(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(output, "{}.{}.{}", self.0, self.1, self.2)
    }
}

pub struct Source {
    pub current: Version,
    pub latest: io::Result<Version>,
}

impl Source {
    pub fn available(&self) -> Option<Version> {
        self.latest
            .as_ref()
            .ok()
            .copied()
            .filter(|&version| version > self.current)
    }

    fn status(&self, prefix: &str) -> Value {
        let label = |version| format!("{prefix}{version}");
        match &self.latest {
            Ok(version) => json!({
                "bundled": label(self.current),
                "latest": label(*version),
                "updateAvailable": self.available().is_some()
            }),
            Err(error) => json!({
                "bundled": label(self.current),
                "error": error.to_string()
            }),
        }
    }
}

pub struct Report {
    pub repo: Source,
    pub mcp: Source,
}

impl Report {
    pub fn is_complete(&self) -> bool {
        self.repo.latest.is_ok() && self.mcp.latest.is_ok()
    }

    pub fn to_json(&self) -> Value {
        json!({
            "github": self.repo.status("v"),
            "npm": self.mcp.status("")
        })
    }
}

pub fn check() -> io::Result<Report> {
    let pinned = parse_json(include_bytes!("../../upstream.json"))?;
    let repo = version_field(&pinned, "repoTag")?;
    let mcp = version_field(&pinned, "mcpVersion")?;
    let query = |host, path, field| {
        let response = get_json(host, path)?;
        if response["draft"].as_bool() == Some(true)
            || response["prerelease"].as_bool() == Some(true)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Not a stable release",
            ));
        }
        version_field(&response, field)
    };
    Ok(Report {
        repo: Source {
            current: repo,
            latest: query(
                "api.github.com",
                "/repos/GPUtw-ai/GPUtw-Skill/releases/latest",
                "tag_name",
            ),
        },
        mcp: Source {
            current: mcp,
            latest: query(
                "registry.npmjs.org",
                "/@gputw%2fmcp-server/latest",
                "version",
            ),
        },
    })
}

fn version_field(object: &Value, field: &str) -> io::Result<Version> {
    object[field]
        .as_str()
        .and_then(Version::parse)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Missing or invalid stable version ({field})"),
            )
        })
}

fn parse_json(bytes: &[u8]) -> io::Result<Value> {
    serde_json::from_slice(bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

struct HttpHandle(*mut c_void);

impl HttpHandle {
    fn new(handle: *mut c_void) -> io::Result<Self> {
        if handle.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(Self(handle))
        }
    }
}

impl Drop for HttpHandle {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}

fn winhttp(result: i32) -> io::Result<()> {
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

fn get_json(host: &str, path: &str) -> io::Result<Value> {
    unsafe {
        let agent = wide(concat!("GPUtw-MCP-Windows/", env!("CARGO_PKG_VERSION")));
        let session = HttpHandle::new(WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        winhttp(WinHttpSetTimeouts(
            session.0,
            NETWORK_TIMEOUT_MS,
            NETWORK_TIMEOUT_MS,
            NETWORK_TIMEOUT_MS,
            NETWORK_TIMEOUT_MS,
        ))?;
        let connection = HttpHandle::new(WinHttpConnect(session.0, wide(host).as_ptr(), 443, 0))?;
        let request = HttpHandle::new(WinHttpOpenRequest(
            connection.0,
            wide("GET").as_ptr(),
            wide(path).as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        let disabled =
            WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION | WINHTTP_DISABLE_REDIRECTS;
        winhttp(WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_DISABLE_FEATURE,
            (&raw const disabled).cast(),
            size_of::<u32>() as u32,
        ))?;
        let headers = wide("Accept: application/json\r\n");
        winhttp(WinHttpSendRequest(
            request.0,
            headers.as_ptr(),
            (headers.len() - 1) as u32,
            null(),
            0,
            0,
            0,
        ))?;
        winhttp(WinHttpReceiveResponse(request.0, null_mut()))?;
        let mut status: u32 = 0;
        let mut size = size_of::<u32>() as u32;
        winhttp(WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&raw mut status).cast(),
            &mut size,
            null_mut(),
        ))?;
        if status != 200 {
            return Err(io::Error::other(format!("HTTP {status}")));
        }

        let mut body = Vec::new();
        let mut chunk = [0; 8192];
        loop {
            let mut size = 0;
            winhttp(WinHttpReadData(
                request.0,
                chunk.as_mut_ptr().cast(),
                chunk.len() as u32,
                &mut size,
            ))?;
            if size == 0 {
                return parse_json(&body);
            }
            if body.len() + size as usize > MAX_RESPONSE {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Response too large",
                ));
            }
            body.extend_from_slice(&chunk[..size as usize]);
        }
    }
}

#[derive(Default)]
pub struct Cache {
    last_attempt: Option<u64>,
    repo_notified: Option<Version>,
    mcp_notified: Option<Version>,
}

impl Cache {
    pub fn load() -> Self {
        let json = cache_path()
            .and_then(|file| fs::File::open(file).ok())
            .and_then(|file| {
                let mut bytes = Vec::new();
                file.take(1024).read_to_end(&mut bytes).ok()?;
                parse_json(&bytes).ok()
            })
            .unwrap_or_default();
        Self {
            last_attempt: json["lastAttempt"].as_u64(),
            repo_notified: version_field(&json, "repoNotified").ok(),
            mcp_notified: version_field(&json, "mcpNotified").ok(),
        }
    }

    pub fn is_due(&self) -> bool {
        is_due(self.last_attempt, now())
    }

    pub fn newly_available(&self, report: &Report) -> bool {
        let new_since = |available: Option<Version>, last: Option<Version>| {
            available.is_some_and(|version| last.is_none_or(|old| version > old))
        };
        new_since(report.repo.available(), self.repo_notified)
            || new_since(report.mcp.available(), self.mcp_notified)
    }

    pub fn record(&mut self, notified: Option<&Report>) {
        self.last_attempt = Some(now());
        if let Some(report) = notified {
            self.repo_notified = self.repo_notified.max(report.repo.available());
            self.mcp_notified = self.mcp_notified.max(report.mcp.available());
        }
        let Some(path) = cache_path() else {
            return;
        };
        let Some(directory) = path.parent() else {
            return;
        };
        if fs::create_dir_all(directory).is_err() {
            return;
        }
        let content = json!({
            "lastAttempt": self.last_attempt,
            "repoNotified": self.repo_notified.map(|value| value.to_string()),
            "mcpNotified": self.mcp_notified.map(|value| value.to_string()),
        });
        let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
        if fs::write(&temporary, content.to_string()).is_ok()
            && fs::rename(&temporary, path).is_err()
        {
            let _ = fs::remove_file(temporary);
        }
    }
}

fn cache_path() -> Option<PathBuf> {
    // Named test groups should not affect or reuse the interactive user's notification history.
    if !automatic_checks_enabled() {
        return None;
    }
    env::var_os("LOCALAPPDATA")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .map(|path| path.join("GPUtw-MCP").join("upstream-updates.json"))
}

pub fn automatic_checks_enabled() -> bool {
    env::var_os("GPUTW_MCP_INSTANCE").is_none_or(|value| value.is_empty())
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn is_due(last_attempt: Option<u64>, now: u64) -> bool {
    last_attempt.is_none_or(|last| now < last || now - last >= CACHE_INTERVAL)
}

#[cfg(test)]
mod tests {
    use super::{is_due, Cache, Report, Source, Version};
    use std::io;

    #[test]
    fn stable_versions_compare_numerically() {
        assert!(Version::parse("v1.10.0") > Version::parse("1.9.9"));
        assert_eq!(Version::parse("v1.0.0"), Version::parse("1.0.0+build.1"));
    }

    #[test]
    fn prerelease_and_malformed_versions_are_ignored() {
        for value in ["v1.3.0-rc.1", "1.02.0", "1.2", "1.2.3.4", "1.2.3+", ""] {
            assert!(Version::parse(value).is_none(), "{value}");
        }
    }

    #[test]
    fn daily_schedule_recovers_from_clock_corrections() {
        assert!(is_due(None, 100));
        assert!(!is_due(Some(100), 100 + 86_399));
        assert!(is_due(Some(100), 100 + 86_400));
        assert!(is_due(Some(101), 100));
    }

    #[test]
    fn one_source_can_notify_when_the_other_is_unavailable() {
        let report = Report {
            repo: Source {
                current: Version(1, 3, 0),
                latest: Err(io::Error::other("GitHub unavailable")),
            },
            mcp: Source {
                current: Version(1, 2, 0),
                latest: Ok(Version(1, 3, 0)),
            },
        };
        assert!(!report.is_complete());
        assert!(Cache::default().newly_available(&report));
        assert!(!Cache {
            mcp_notified: Some(Version(1, 3, 0)),
            ..Cache::default()
        }
        .newly_available(&report));
        assert_eq!(report.to_json()["npm"]["updateAvailable"], true);
        assert_eq!(report.to_json()["github"]["error"], "GitHub unavailable");
    }
}
