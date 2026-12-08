use crate::tray::{self, Tray};
use serde_json::Value;
use std::env;
use std::ffi::OsString;
use std::io::{self, BufRead, BufReader, Write};
use std::mem::size_of_val;
use std::os::windows::ffi::OsStringExt;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::ptr::{null, null_mut};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Security::Authorization::{GetSecurityInfo, SE_KERNEL_OBJECT};
use windows_sys::Win32::Security::{
    EqualSid, GetTokenInformation, TokenOwner, TokenUser, OWNER_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR, PSID, TOKEN_QUERY,
};
use windows_sys::Win32::System::JobObjects::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(25);
const CLIENT_CLOSE_GRACE: Duration = Duration::from_secs(2);
const UNSAFE_NODE_VARIABLES: [&str; 4] = [
    "NODE_OPTIONS",
    "NODE_PATH",
    "NODE_COMPILE_CACHE",
    "NODE_TLS_REJECT_UNAUTHORIZED",
];

struct Handle(usize);

impl Handle {
    fn new(handle: HANDLE) -> io::Result<Self> {
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(handle as usize))
    }

    fn raw(&self) -> HANDLE {
        self.0 as HANDLE
    }

    fn is_set(&self) -> io::Result<bool> {
        match unsafe { WaitForSingleObject(self.raw(), 0) } {
            WAIT_OBJECT_0 => Ok(true),
            WAIT_TIMEOUT => Ok(false),
            _ => Err(io::Error::last_os_error()),
        }
    }

    fn signal(&self) {
        unsafe { SetEvent(self.raw()) };
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.raw()) };
    }
}

fn event(name: Option<&[u16]>) -> io::Result<Handle> {
    Handle::new(unsafe { CreateEventW(null(), 1, 0, name.map_or(null(), <[u16]>::as_ptr)) })
}

struct Descriptor(PSECURITY_DESCRIPTOR);

impl Drop for Descriptor {
    fn drop(&mut self) {
        unsafe { LocalFree(self.0) };
    }
}

/// Named objects are shared by every launcher in the logon session. Another account that
/// creates them first could otherwise hold the shutdown event or the tray mutex.
fn shared(object: Handle) -> io::Result<Handle> {
    unsafe {
        let mut owner: PSID = null_mut();
        let mut descriptor: PSECURITY_DESCRIPTOR = null_mut();
        let status = GetSecurityInfo(
            object.raw(),
            SE_KERNEL_OBJECT,
            OWNER_SECURITY_INFORMATION,
            &mut owner,
            null_mut(),
            null_mut(),
            null_mut(),
            &mut descriptor,
        );
        if status != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(status as i32));
        }
        let _descriptor = Descriptor(descriptor);

        let mut token = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return Err(io::Error::last_os_error());
        }
        let token = Handle::new(token)?;
        // TOKEN_USER and TOKEN_OWNER both begin with the SID pointer. The default owner can
        // be the Administrators group for an elevated process.
        for class in [TokenUser, TokenOwner] {
            let mut buffer = [0u64; 16];
            let mut length = 0;
            if GetTokenInformation(
                token.raw(),
                class,
                buffer.as_mut_ptr().cast(),
                size_of_val(&buffer) as u32,
                &mut length,
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
            if EqualSid(owner, *buffer.as_ptr().cast::<PSID>()) != 0 {
                return Ok(object);
            }
        }
    }
    Err(io::Error::other(
        "GPUtw MCP shared state in this Windows session belongs to another account",
    ))
}

struct Group {
    quit: Handle,
    owner: Handle,
    window_class: String,
}

impl Group {
    fn open() -> io::Result<Self> {
        let suffix = env::var("GPUTW_MCP_INSTANCE").unwrap_or_default();
        if suffix.len() > 64
            || !suffix
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            return Err(io::Error::other("Invalid GPUTW_MCP_INSTANCE"));
        }
        let suffix = if suffix.is_empty() {
            suffix
        } else {
            format!(".{suffix}")
        };
        let quit = shared(event(Some(&tray::wide(&format!(
            "Local\\GPUtwMcp.Closing{suffix}"
        ))))?)?;
        let owner = shared(Handle::new(unsafe {
            CreateMutexW(
                null(),
                0,
                tray::wide(&format!("Local\\GPUtwMcp.Tray{suffix}")).as_ptr(),
            )
        })?)?;
        Ok(Self {
            quit,
            owner,
            window_class: format!("GPUtwMcpTrayWindow{suffix}"),
        })
    }
}

struct Signals {
    ready: Handle,
    client_closed: Handle,
    output_done: Handle,
}

impl Signals {
    fn new() -> io::Result<Self> {
        Ok(Self {
            ready: event(None)?,
            client_closed: event(None)?,
            output_done: event(None)?,
        })
    }
}

fn user_key() -> Option<OsString> {
    let subkey = tray::wide("Environment");
    let name = tray::wide("GPUTW_API_KEY");
    let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ;
    let mut size = 0;
    unsafe {
        if RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            name.as_ptr(),
            flags,
            null_mut(),
            null_mut(),
            &mut size,
        ) != ERROR_SUCCESS
            || size < 2
        {
            return None;
        }
        let mut value = vec![0u16; (size as usize).div_ceil(2)];
        if RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            name.as_ptr(),
            flags,
            null_mut(),
            value.as_mut_ptr().cast(),
            &mut size,
        ) != ERROR_SUCCESS
        {
            return None;
        }
        let end = value.iter().position(|&unit| unit == 0)?;
        (end > 0).then(|| OsString::from_wide(&value[..end]))
    }
}

struct Worker {
    process: Child,
    _job: Handle,
}

impl Worker {
    fn start(signals: &Arc<Signals>) -> io::Result<Self> {
        let bundle = env::current_exe()?.with_file_name("runtime");
        let node = bundle.join("node.exe");
        let entry = bundle.join("stdio.mjs");
        if !(node.is_file() && entry.is_file()) {
            return Err(io::Error::other(
                "Packaged runtime/node.exe or runtime/stdio.mjs is missing",
            ));
        }
        let job = Handle::new(unsafe { CreateJobObjectW(null(), null()) })?;
        let limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION {
            BasicLimitInformation: JOBOBJECT_BASIC_LIMIT_INFORMATION {
                LimitFlags: JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                ..Default::default()
            },
            ..Default::default()
        };
        if unsafe {
            SetInformationJobObject(
                job.raw(),
                JobObjectExtendedLimitInformation,
                (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                size_of_val(&limits) as u32,
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }

        let mut command = Command::new(node);
        command
            .arg(entry)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .creation_flags(CREATE_NO_WINDOW);
        // The worker holds the API key. These variables would let the caller's environment
        // load other code into it or turn off TLS certificate checks.
        for name in UNSAFE_NODE_VARIABLES {
            command.env_remove(name);
        }
        if env::var_os("GPUTW_API_KEY").is_none_or(|value| value.is_empty()) {
            if let Some(key) = user_key() {
                command.env("GPUTW_API_KEY", key);
            }
        }
        let mut worker = Self {
            process: command.spawn()?,
            _job: job,
        };
        if unsafe { AssignProcessToJobObject(worker._job.raw(), worker.raw()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut input = worker.process.stdin.take().expect("piped stdin");
        let output = worker.process.stdout.take().expect("piped stdout");
        let input_signals = Arc::clone(signals);
        thread::Builder::new()
            .name("MCP input".into())
            .spawn(move || {
                let _ = io::copy(&mut io::stdin().lock(), &mut input);
                input_signals.client_closed.signal();
                drop(input);
            })?;
        let output_signals = Arc::clone(signals);
        thread::Builder::new()
            .name("MCP output".into())
            .spawn(move || {
                if forward_output(BufReader::new(output), io::stdout().lock(), &output_signals)
                    .is_err()
                {
                    output_signals.client_closed.signal();
                }
                output_signals.output_done.signal();
            })?;
        Ok(worker)
    }

    fn raw(&self) -> HANDLE {
        self.process.as_raw_handle() as HANDLE
    }

    fn stop(&mut self) {
        if !matches!(self.process.try_wait(), Ok(Some(_))) {
            let _ = self.process.kill();
            let _ = self.process.wait();
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.stop();
    }
}

fn forward_output(
    mut source: impl BufRead,
    mut output: impl Write,
    signals: &Signals,
) -> io::Result<()> {
    let mut line = Vec::new();
    let mut ready = false;
    while source.read_until(b'\n', &mut line)? > 0 {
        output.write_all(&line)?;
        output.flush()?;
        if !ready && is_initialize_response(&line) {
            ready = true;
            signals.ready.signal();
        }
        line.clear();
    }
    Ok(())
}

fn is_initialize_response(line: &[u8]) -> bool {
    let Ok(message) = serde_json::from_slice::<Value>(line) else {
        return false;
    };
    let result = &message["result"];
    result["protocolVersion"].is_string()
        && result["serverInfo"].is_object()
        && result["capabilities"].is_object()
}

pub fn run() -> io::Result<()> {
    let group = Group::open()?;
    if group.quit.is_set()? {
        return Err(io::Error::other(
            "GPUtw MCP is shutting down. Reconnect from the MCP client.",
        ));
    }
    let signals = Arc::new(Signals::new()?);
    let mut worker = Worker::start(&signals)?;
    let mut monitor = Monitor {
        group: &group,
        signals: &signals,
        tray: None,
        owns_tray: false,
    };
    let result = monitor.wait(&mut worker);
    worker.stop();
    result
}

struct Monitor<'a> {
    group: &'a Group,
    signals: &'a Signals,
    tray: Option<Tray>,
    owns_tray: bool,
}

impl Monitor<'_> {
    fn wait(&mut self, worker: &mut Worker) -> io::Result<()> {
        let handshake_deadline = Instant::now() + HANDSHAKE_TIMEOUT;
        let mut close_deadline = None;
        let mut tray_warning = false;
        loop {
            if self.group.quit.is_set()? {
                return Ok(());
            }
            let now = Instant::now();
            if close_deadline.is_none() && self.signals.client_closed.is_set()? {
                close_deadline = Some(now + CLIENT_CLOSE_GRACE);
            }
            if let Some(status) = worker.process.try_wait()? {
                unsafe { WaitForSingleObject(self.signals.output_done.raw(), 2000) };
                if close_deadline.is_some() || self.signals.client_closed.is_set()? {
                    return Ok(());
                }
                return Err(io::Error::other(format!(
                    "Official MCP exited unexpectedly ({status})"
                )));
            }
            let ready = self.signals.ready.is_set()?;
            let deadline = close_deadline.or_else(|| (!ready).then_some(handshake_deadline));
            if deadline.is_some_and(|time| now >= time) {
                return if close_deadline.is_some() {
                    Ok(())
                } else {
                    Err(io::Error::other(
                        "Official MCP did not complete initialization within 25 seconds",
                    ))
                };
            }
            let mut timeout = deadline.map_or(INFINITE, |time| {
                time.saturating_duration_since(now).as_millis().max(1) as u32
            });
            if let Some(tray) = &self.tray {
                if !tray.refresh(ready) {
                    if !tray_warning {
                        eprintln!("GPUtw MCP: Windows notification area is unavailable. Retrying.");
                        tray_warning = true;
                    }
                    timeout = timeout.min(1000);
                }
            }

            let mut handles = vec![self.group.quit.raw(), worker.raw()];
            if close_deadline.is_none() {
                handles.push(self.signals.client_closed.raw());
            }
            if !ready {
                handles.push(self.signals.ready.raw());
            }
            let owner_index = handles.len() as u32;
            if !self.owns_tray {
                handles.push(self.group.owner.raw());
            }
            let count = handles.len() as u32;
            let result = unsafe {
                MsgWaitForMultipleObjects(count, handles.as_ptr(), 0, timeout, QS_ALLINPUT)
            };
            if result == WAIT_FAILED {
                return Err(io::Error::last_os_error());
            }
            if result == WAIT_OBJECT_0 + count {
                tray::dispatch_messages();
            } else if !self.owns_tray
                && (result == WAIT_OBJECT_0 + owner_index
                    || result == WAIT_ABANDONED_0 + owner_index)
            {
                self.owns_tray = true;
                let info = tray::Lifetime {
                    quit: self.group.quit.raw(),
                    client_closed: self.signals.client_closed.raw(),
                    child: worker.raw(),
                };
                match Tray::new(&self.group.window_class, info) {
                    Ok(tray) => self.tray = Some(tray),
                    Err(error) => eprintln!("GPUtw MCP: Could not create the tray window: {error}"),
                }
            }
        }
    }
}

impl Drop for Monitor<'_> {
    fn drop(&mut self) {
        drop(self.tray.take());
        if self.owns_tray {
            unsafe { ReleaseMutex(self.group.owner.raw()) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::is_initialize_response;

    #[test]
    fn only_initialization_result_marks_the_connection_ready() {
        assert!(is_initialize_response(
            br#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-06-18","serverInfo":{"name":"gputw"},"capabilities":{"tools":{}}}}"#
        ));
        assert!(!is_initialize_response(
            br#"{"id":1,"error":{"message":"unsupported"}}"#
        ));
        assert!(!is_initialize_response(
            br#"{"id":2,"result":{"tools":[]}}"#
        ));
        assert!(!is_initialize_response(b"invalid"));
    }
}
