//! Volatile registry entries that list the running `--stdio` connections. No secrets.

use crate::instance;
use crate::keys::name::KeyName;
use crate::keys::resolve::KeySource;
use crate::win::wide;
use std::io;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_FILE_NOT_FOUND, ERROR_INVALID_PARAMETER, ERROR_SUCCESS,
    FILETIME, INVALID_HANDLE_VALUE, WAIT_TIMEOUT, WIN32_ERROR,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteKeyW, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW,
    RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_OPEN_CREATE_OPTIONS,
    REG_OPTION_NON_VOLATILE, REG_OPTION_VOLATILE, REG_SZ, RRF_RT_REG_SZ,
};
use windows_sys::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, WaitForSingleObject, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE,
};

const ROOT: &str = r"Software\GPUtw-MCP";
const MAX_TEXT: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connection {
    pub pid: u32,
    pub created: u64,
    pub client: String,
    pub key: Option<KeyName>,
    pub source: KeySource,
}

pub fn base_path(instance: Option<&str>) -> String {
    match instance {
        Some(name) => format!(r"{ROOT}\Instances\{name}\Connections"),
        None => format!(r"{ROOT}\Connections"),
    }
}

pub fn entry_name(pid: u32, created: u64) -> String {
    format!("{pid}-{created}")
}

pub fn parse_entry(name: &str) -> Option<(u32, u64)> {
    let (pid, created) = name.split_once('-')?;
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(pid) || !digits(created) {
        return None;
    }
    Some((pid.parse().ok()?, created.parse().ok()?))
}

pub fn is_bidi_control(c: char) -> bool {
    matches!(
        c,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

pub fn sanitize(text: &str) -> String {
    text.chars()
        .filter(|&c| !c.is_control() && !is_bidi_control(c))
        .take(MAX_TEXT)
        .collect()
}

pub fn count_for(connections: &[Connection], name: &KeyName) -> usize {
    connections
        .iter()
        .filter(|connection| connection.key.as_ref() == Some(name))
        .count()
}

struct RegKey(HKEY);

fn check(status: WIN32_ERROR) -> io::Result<()> {
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(status as i32))
    }
}

impl RegKey {
    fn create(parent: HKEY, path: &str, options: REG_OPEN_CREATE_OPTIONS) -> io::Result<Self> {
        let path = wide(path);
        let mut key = null_mut();
        check(unsafe {
            RegCreateKeyExW(
                parent,
                path.as_ptr(),
                0,
                null(),
                options,
                KEY_READ | KEY_WRITE,
                null(),
                &mut key,
                null_mut(),
            )
        })?;
        Ok(Self(key))
    }

    fn open(parent: HKEY, path: &str) -> io::Result<Option<Self>> {
        let path = wide(path);
        let mut key = null_mut();
        match unsafe { RegOpenKeyExW(parent, path.as_ptr(), 0, KEY_READ | KEY_WRITE, &mut key) } {
            ERROR_SUCCESS => Ok(Some(Self(key))),
            ERROR_FILE_NOT_FOUND => Ok(None),
            status => Err(io::Error::from_raw_os_error(status as i32)),
        }
    }

    fn set(&self, name: &str, value: &str) -> io::Result<()> {
        let name = wide(name);
        let value = wide(value);
        check(unsafe {
            RegSetValueExW(
                self.0,
                name.as_ptr(),
                0,
                REG_SZ,
                value.as_ptr().cast(),
                (value.len() * 2) as u32,
            )
        })
    }

    fn subkeys(&self) -> Vec<String> {
        let mut names = Vec::new();
        for index in 0u32.. {
            let mut buffer = [0u16; 256];
            let mut length = buffer.len() as u32;
            let status = unsafe {
                RegEnumKeyExW(
                    self.0,
                    index,
                    buffer.as_mut_ptr(),
                    &mut length,
                    null(),
                    null_mut(),
                    null_mut(),
                    null_mut(),
                )
            };
            if status != ERROR_SUCCESS {
                break;
            }
            names.push(String::from_utf16_lossy(&buffer[..length as usize]));
        }
        names
    }

    fn value(&self, subkey: &str, name: &str) -> String {
        let subkey = wide(subkey);
        let name = wide(name);
        let mut buffer = [0u16; 256];
        let mut size = (buffer.len() * 2) as u32;
        let status = unsafe {
            RegGetValueW(
                self.0,
                subkey.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                null_mut(),
                buffer.as_mut_ptr().cast(),
                &mut size,
            )
        };
        if status != ERROR_SUCCESS {
            return String::new();
        }
        let units = &buffer[..(size as usize / 2).min(buffer.len())];
        let end = units
            .iter()
            .position(|&unit| unit == 0)
            .unwrap_or(units.len());
        sanitize(&String::from_utf16_lossy(&units[..end]))
    }

    fn delete(&self, subkey: &str) {
        let subkey = wide(subkey);
        unsafe { RegDeleteKeyW(self.0, subkey.as_ptr()) };
    }
}

impl Drop for RegKey {
    fn drop(&mut self) {
        unsafe { RegCloseKey(self.0) };
    }
}

/// Removes this connection's entry when the session ends. Logoff also clears it.
pub struct Registration {
    path: String,
}

impl Drop for Registration {
    fn drop(&mut self) {
        let path = wide(&self.path);
        unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, path.as_ptr()) };
    }
}

pub fn register(key: Option<&KeyName>, source: KeySource) -> io::Result<Registration> {
    register_at(&base_path(instance::current()?.as_deref()), key, source)
}

fn register_at(base: &str, key: Option<&KeyName>, source: KeySource) -> io::Result<Registration> {
    let pid = std::process::id();
    let Liveness::Alive(created) = process_liveness(pid) else {
        return Err(io::Error::other("cannot read this process's creation time"));
    };
    let parent = RegKey::create(HKEY_CURRENT_USER, base, REG_OPTION_NON_VOLATILE)?;
    let entry = entry_name(pid, created);
    let child = RegKey::create(parent.0, &entry, REG_OPTION_VOLATILE)?;
    child.set(
        "client",
        &sanitize(&parent_process_name().unwrap_or_default()),
    )?;
    child.set("key", key.map_or("", KeyName::as_str))?;
    child.set("source", source.as_str())?;
    Ok(Registration {
        path: format!(r"{base}\{entry}"),
    })
}

pub fn list() -> io::Result<Vec<Connection>> {
    list_at(&base_path(instance::current()?.as_deref()))
}

fn list_at(base: &str) -> io::Result<Vec<Connection>> {
    let Some(parent) = RegKey::open(HKEY_CURRENT_USER, base)? else {
        return Ok(Vec::new());
    };
    let mut connections = Vec::new();
    for entry in parent.subkeys() {
        let Some((pid, created)) = parse_entry(&entry) else {
            continue;
        };
        match process_liveness(pid) {
            Liveness::Alive(time) if time == created => {}
            // Access denied and similar: the process may still run, so keep its entry.
            Liveness::Unknown => {}
            _ => {
                parent.delete(&entry);
                continue;
            }
        }
        connections.push(Connection {
            pid,
            created,
            client: parent.value(&entry, "client"),
            key: KeyName::parse(&parent.value(&entry, "key")),
            source: KeySource::parse(&parent.value(&entry, "source")).unwrap_or(KeySource::Unset),
        });
    }
    connections.sort_by_key(|connection| connection.created);
    Ok(connections)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Liveness {
    /// Running, with this creation time, so a reused PID does not match.
    Alive(u64),
    /// No such process, or it has exited.
    Gone,
    /// The process could not be opened, for example because access was denied.
    Unknown,
}

/// Only "no such process" proves that a process is gone when `OpenProcess` fails.
fn liveness_after_open_error(code: u32) -> Liveness {
    if code == ERROR_INVALID_PARAMETER {
        Liveness::Gone
    } else {
        Liveness::Unknown
    }
}

pub fn process_liveness(pid: u32) -> Liveness {
    unsafe {
        let process = OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
            0,
            pid,
        );
        if process.is_null() {
            return liveness_after_open_error(GetLastError());
        }
        let alive = WaitForSingleObject(process, 0) == WAIT_TIMEOUT;
        let mut creation = FILETIME::default();
        let mut exit = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        let read = GetProcessTimes(process, &mut creation, &mut exit, &mut kernel, &mut user) != 0;
        CloseHandle(process);
        match (alive, read) {
            (false, _) => Liveness::Gone,
            (true, true) => Liveness::Alive(
                (u64::from(creation.dwHighDateTime) << 32) | u64::from(creation.dwLowDateTime),
            ),
            (true, false) => Liveness::Unknown,
        }
    }
}

/// The executable name of the MCP client that started this launcher.
fn parent_process_name() -> Option<String> {
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut processes = Vec::new();
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(snapshot, &mut entry) != 0;
        while more {
            processes.push((
                entry.th32ProcessID,
                entry.th32ParentProcessID,
                entry.szExeFile,
            ));
            more = Process32NextW(snapshot, &mut entry) != 0;
        }
        CloseHandle(snapshot);
        let me = std::process::id();
        let parent = processes.iter().find(|process| process.0 == me)?.1;
        let name = processes.iter().find(|process| process.0 == parent)?.2;
        let end = name
            .iter()
            .position(|&unit| unit == 0)
            .unwrap_or(name.len());
        Some(String::from_utf16_lossy(&name[..end]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(text: &str) -> KeyName {
        KeyName::parse(text).unwrap()
    }

    #[test]
    fn paths_carry_the_test_group() {
        assert_eq!(base_path(None), r"Software\GPUtw-MCP\Connections");
        assert_eq!(
            base_path(Some("t1")),
            r"Software\GPUtw-MCP\Instances\t1\Connections"
        );
    }

    #[test]
    fn entry_names_round_trip_and_reject_junk() {
        assert_eq!(
            parse_entry(&entry_name(42, 133_000_000_000_000_000)),
            Some((42, 133_000_000_000_000_000))
        );
        for junk in ["12", "a-1", "1-", "-1", "+1-2", "1-+2", "1-2-3"] {
            assert_eq!(parse_entry(junk), None, "{junk}");
        }
    }

    #[test]
    fn text_from_the_registry_is_sanitized() {
        assert_eq!(sanitize("co\u{202E}dex\n.exe\t"), "codex.exe");
        assert_eq!(sanitize(&"a".repeat(80)).len(), 64);
    }

    #[test]
    fn connections_are_counted_per_key() {
        let connection = |key: Option<&str>| Connection {
            pid: 1,
            created: 1,
            client: "codex.exe".into(),
            key: key.map(name),
            source: KeySource::Flag,
        };
        let all = [
            connection(Some("school")),
            connection(Some("school")),
            connection(None),
        ];
        assert_eq!(count_for(&all, &name("school")), 2);
        assert_eq!(count_for(&all, &name("lab")), 0);
    }

    #[test]
    fn only_a_missing_process_counts_as_gone() {
        assert_eq!(
            liveness_after_open_error(ERROR_INVALID_PARAMETER),
            Liveness::Gone
        );
        assert_eq!(
            liveness_after_open_error(windows_sys::Win32::Foundation::ERROR_ACCESS_DENIED),
            Liveness::Unknown
        );
        assert!(matches!(
            process_liveness(std::process::id()),
            Liveness::Alive(_)
        ));
        // PIDs are multiples of four, so this one never exists.
        assert_eq!(process_liveness(0xFFFF_FFF3), Liveness::Gone);
    }

    #[test]
    fn registrations_are_listed_until_dropped() {
        let group = format!(r"{ROOT}\Instances\unit-{}-registry", std::process::id());
        let base = format!(r"{group}\Connections");
        let registration = register_at(&base, Some(&name("school")), KeySource::Flag).unwrap();
        let listed = list_at(&base).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].pid, std::process::id());
        assert_eq!(listed[0].key, Some(name("school")));
        assert_eq!(listed[0].source, KeySource::Flag);
        drop(registration);
        assert!(list_at(&base).unwrap().is_empty());
        let group = wide(&group);
        unsafe {
            windows_sys::Win32::System::Registry::RegDeleteTreeW(HKEY_CURRENT_USER, group.as_ptr())
        };
    }
}
