use crate::clock::SystemClock;
use crate::connections;
use crate::data::DataDir;
use crate::instance;
use crate::keys::legacy::UserEnvironment;
use crate::keys::manager::{KeyManager, SessionCheck};
use crate::keys::name::KeyName;
use crate::keys::probe::GpuTwProber;
use crate::keys::resolve::{self, KeySource, Resolution, ResolveError};
use crate::keys::secret::Secret;
use crate::keys::status::KeyState;
use crate::keys::store::{KeyFile, Reminder};
use crate::keys::vault::{self, CredentialVault};
use crate::notice::{self, Notice, NoticeAction};
use crate::text::{fill, t};
use crate::tray::{self, Tray};
use crate::win::{event, shared, wide, Handle};
use serde_json::Value;
use std::io::{self, BufRead, BufReader, Write};
use std::mem::size_of_val;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::ptr::null;
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::JobObjects::*;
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
/// How long a refused connection keeps its own icon up to show why.
const REFUSAL_NOTICE_TIME: Duration = Duration::from_secs(6);
/// How long a key notice waits for this group's tray icon to appear.
const NOTICE_DELIVERY_WINDOW: Duration = Duration::from_secs(30);

struct Group {
    quit: Handle,
    owner: Handle,
    window_class: String,
}

impl Group {
    fn open() -> io::Result<Self> {
        let suffix = instance::suffix()?;
        let quit = shared(event(Some(&wide(&format!(
            "Local\\GPUtwMcp.Closing{suffix}"
        ))))?)?;
        let owner = shared(Handle::new(unsafe {
            CreateMutexW(
                null(),
                0,
                wide(&format!("Local\\GPUtwMcp.Tray{suffix}")).as_ptr(),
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

struct Worker {
    process: Child,
    _job: Handle,
}

impl Worker {
    fn start(signals: &Arc<Signals>, key: Option<&Secret>) -> io::Result<Self> {
        let bundle = std::env::current_exe()?.with_file_name("runtime");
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
        apply_worker_env(&mut command, key);
        let mut worker = Self {
            process: command.spawn()?,
            _job: job,
        };
        drop(command);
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

/// The worker holds the API key. The Node variables would let the caller's environment load
/// other code into it or turn off TLS certificate checks, and the resolved key always
/// replaces whatever the worker would inherit (or removes it when there is none).
fn apply_worker_env(command: &mut Command, key: Option<&Secret>) {
    for name in UNSAFE_NODE_VARIABLES {
        command.env_remove(name);
    }
    match key {
        Some(secret) => {
            command.env(resolve::VARIABLE, secret.expose());
        }
        None => {
            command.env_remove(resolve::VARIABLE);
        }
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

/// The grayed tray menu line for this connection's key.
pub fn key_line(source: KeySource, name: Option<&KeyName>, state: Option<KeyState>) -> String {
    let text = t();
    match (source, name) {
        (KeySource::Flag | KeySource::Default, Some(name)) => {
            match state.filter(|state| state.needs_attention()) {
                Some(state) => fill(
                    text.tray_key_named_state,
                    &[("name", name.as_str()), ("state", &state.label(text))],
                ),
                None => fill(text.tray_key_named, &[("name", name.as_str())]),
            }
        }
        (KeySource::ClientEnv, _) => text.tray_key_client_env.to_owned(),
        (KeySource::Registry, _) => text.tray_key_registry.to_owned(),
        _ => text.tray_key_none.to_owned(),
    }
}

/// The reminder `key_notice` would show for this check. A rejected or expired key gets its
/// own notice, so its due reminder is neither claimed nor recorded as shown.
fn notice_reminder(check: &SessionCheck) -> Option<Reminder> {
    match (check.state, check.reminder) {
        (KeyState::Rejected | KeyState::Expired, _) => None,
        (_, Some(Reminder::Today)) => Some(Reminder::Today),
        (KeyState::Expiring(_), Some(stage)) => Some(stage),
        _ => None,
    }
}

/// The notice for a named key that GPUtw rejected, that is past its expiry date, or whose
/// expiry reminder is due.
pub fn key_notice(name: &KeyName, check: &SessionCheck) -> Option<Notice> {
    let text = t();
    let (title, body) = match (check.state, check.reminder) {
        (KeyState::Rejected, _) => (
            text.notice_key_rejected_title,
            text.notice_key_rejected_body,
        ),
        (KeyState::Expired, _) => (text.notice_key_expired_title, text.notice_key_expired_body),
        (_, Some(Reminder::Today)) => (text.notice_key_today_title, text.notice_key_today_body),
        (KeyState::Expiring(_), Some(_)) => (
            text.notice_key_expiring_title,
            text.notice_key_expiring_body,
        ),
        _ => return None,
    };
    let date = check
        .expires
        .map(|date| date.to_string())
        .unwrap_or_default();
    let days = check.state.days_left().unwrap_or(0).to_string();
    let values = [
        ("name", name.as_str()),
        ("date", date.as_str()),
        ("days", days.as_str()),
    ];
    Some(Notice {
        title: fill(title, &values),
        body: fill(body, &values),
        action: NoticeAction::Manager,
        warning: true,
    })
}

pub fn refusal_notice(error: &ResolveError) -> Notice {
    let text = t();
    let (name, title, body) = match error {
        ResolveError::Missing(name) => (
            name,
            text.notice_key_missing_title,
            text.notice_key_missing_body,
        ),
        ResolveError::Unreadable(name, error) if vault::is_unavailable(error) => {
            (name, text.notice_vault_title, text.notice_vault_body)
        }
        ResolveError::Unreadable(name, _) => (
            name,
            text.notice_vault_title,
            text.notice_key_unreadable_body,
        ),
    };
    let values = [("name", name.as_str())];
    Notice {
        title: fill(title, &values),
        body: fill(body, &values),
        action: NoticeAction::Manager,
        warning: true,
    }
}

fn resolve_key(flag: Option<&KeyName>) -> Result<Resolution, ResolveError> {
    let vault = CredentialVault::for_instance(instance::current().ok().flatten().as_deref());
    let default = DataDir::user()
        .ok()
        .and_then(|dir| KeyFile::load(&dir).default);
    resolve::resolve(
        flag,
        resolve::client_env(),
        default.as_ref(),
        &vault,
        &UserEnvironment,
    )
}

/// Checks the connection's named key in the background so the worker starts at once.
struct KeyWatch {
    done: Arc<Handle>,
    result: Receiver<Option<SessionCheck>>,
}

impl KeyWatch {
    fn start(name: KeyName) -> io::Result<Self> {
        let done = Arc::new(event(None)?);
        let signal = Arc::clone(&done);
        let (sender, result) = mpsc::channel();
        thread::Builder::new()
            .name("GPUtw key check".into())
            .spawn(move || {
                let _ = sender.send(check_session_key(&name));
                signal.signal();
            })?;
        Ok(Self { done, result })
    }
}

fn with_manager<T>(use_manager: impl FnOnce(&KeyManager<'_>) -> Option<T>) -> Option<T> {
    let vault = CredentialVault::current().ok()?;
    let dir = DataDir::user().ok()?;
    let manager = KeyManager {
        vault: &vault,
        prober: &GpuTwProber,
        clock: &SystemClock,
        dir: &dir,
    };
    use_manager(&manager)
}

fn check_session_key(name: &KeyName) -> Option<SessionCheck> {
    with_manager(|manager| manager.session_check(name).ok())
}

/// Records the reminder for this connection. `false` when another connection already did,
/// or when `keys.json` cannot be updated.
fn claim_reminder(name: &KeyName, stage: Reminder) -> bool {
    with_manager(|manager| manager.claim_reminder(name, stage).ok()).unwrap_or(false)
}

/// Undoes `claim_reminder` for a notice that was never shown, so the next connection retries.
fn release_reminder(name: &KeyName, stage: Reminder) {
    let _ = with_manager(|manager| manager.release_reminder(name, stage).ok());
}

/// A key notice waiting for this group's tray icon.
struct PendingNotice {
    notice: Notice,
    deadline: Instant,
    /// The reminder this notice claimed; released if the notice is never shown.
    reminder: Option<(KeyName, Reminder)>,
}

impl PendingNotice {
    /// A reminder left undelivered is released for a later connection; any other notice
    /// (a rejected or expired key) would be lost, so it gets a temporary icon of its own.
    fn shows_alone_when_late(&self) -> bool {
        self.reminder.is_none()
    }
}

/// Shows the notice with its own temporary icon without holding up the MCP relay.
fn show_alone_in_background(notice: Notice) {
    let _ = thread::Builder::new()
        .name("GPUtw key notice".into())
        .spawn(move || notice::show_alone(&notice, REFUSAL_NOTICE_TIME));
}

pub fn run(key: Option<KeyName>) -> io::Result<()> {
    let group = Group::open()?;
    if group.quit.is_set()? {
        return Err(io::Error::other(
            "GPUtw MCP is shutting down. Reconnect from the MCP client.",
        ));
    }
    let mut resolution = match resolve_key(key.as_ref()) {
        Ok(resolution) => resolution,
        Err(error) => {
            let notice = refusal_notice(&error);
            if !notice::deliver(&group.window_class, &notice) {
                notice::show_alone(&notice, REFUSAL_NOTICE_TIME);
            }
            return Err(io::Error::other(error.to_string()));
        }
    };
    let _registration = connections::register(resolution.name.as_ref(), resolution.source).ok();
    let signals = Arc::new(Signals::new()?);
    let mut worker = Worker::start(&signals, resolution.secret.as_ref())?;
    drop(resolution.secret.take());
    let watch = match (&resolution.name, resolution.source) {
        (Some(name), KeySource::Flag | KeySource::Default) => KeyWatch::start(name.clone()).ok(),
        _ => None,
    };
    let mut monitor = Monitor {
        group: &group,
        signals: &signals,
        tray: None,
        owns_tray: false,
        source: resolution.source,
        name: resolution.name.clone(),
        key_line: key_line(resolution.source, resolution.name.as_ref(), None),
        watch,
        notices: Vec::new(),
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
    source: KeySource,
    name: Option<KeyName>,
    key_line: String,
    watch: Option<KeyWatch>,
    notices: Vec<PendingNotice>,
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
            self.deliver_notices(now);
            if !self.notices.is_empty() {
                timeout = timeout.min(500);
            }

            let mut handles = vec![self.group.quit.raw(), worker.raw()];
            if close_deadline.is_none() {
                handles.push(self.signals.client_closed.raw());
            }
            if !ready {
                handles.push(self.signals.ready.raw());
            }
            let watch_index = self.watch.as_ref().map(|watch| {
                handles.push(watch.done.raw());
                handles.len() as u32 - 1
            });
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
            } else if watch_index.is_some_and(|index| result == WAIT_OBJECT_0 + index) {
                self.finish_watch();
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
                    Ok(tray) => {
                        tray.set_key_line(self.key_line.clone());
                        self.tray = Some(tray);
                    }
                    Err(error) => eprintln!("GPUtw MCP: Could not create the tray window: {error}"),
                }
            }
        }
    }

    fn finish_watch(&mut self) {
        let Some(watch) = self.watch.take() else {
            return;
        };
        let Ok(Some(mut check)) = watch.result.try_recv() else {
            return;
        };
        self.key_line = key_line(self.source, self.name.as_ref(), Some(check.state));
        if let Some(tray) = &self.tray {
            tray.set_key_line(self.key_line.clone());
        }
        let Some(name) = self.name.clone() else {
            return;
        };
        // Connections that start together all see the same due reminder; only the one that
        // claims it shows it. A rejected or expired key shows its own notice instead.
        check.reminder = notice_reminder(&check);
        if let Some(stage) = check.reminder {
            if !claim_reminder(&name, stage) {
                check.reminder = None;
            }
        }
        match key_notice(&name, &check) {
            Some(notice) => self.notices.push(PendingNotice {
                notice,
                deadline: Instant::now() + NOTICE_DELIVERY_WINDOW,
                reminder: check.reminder.map(|stage| (name, stage)),
            }),
            None => {
                if let Some(stage) = check.reminder {
                    release_reminder(&name, stage);
                }
            }
        }
    }

    /// Retries until this group's tray icon accepts the notice or the window passes. A
    /// reminder that was never shown is released so a later connection shows it; any other
    /// notice is then shown with a temporary icon of its own.
    fn deliver_notices(&mut self, now: Instant) {
        let class = &self.group.window_class;
        let mut undelivered = Vec::new();
        self.notices.retain_mut(|pending| {
            if now >= pending.deadline {
                if pending.shows_alone_when_late() {
                    show_alone_in_background(pending.notice.clone());
                }
                undelivered.extend(pending.reminder.take());
                return false;
            }
            !notice::deliver(class, &pending.notice)
        });
        for (name, stage) in undelivered {
            release_reminder(&name, stage);
        }
    }
}

impl Drop for Monitor<'_> {
    fn drop(&mut self) {
        // The connection ended before its tray icon took these notices.
        for pending in self.notices.drain(..) {
            if let Some((name, stage)) = pending.reminder {
                release_reminder(&name, stage);
            }
        }
        drop(self.tray.take());
        if self.owns_tray {
            unsafe { ReleaseMutex(self.group.owner.raw()) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::Date;
    use crate::keys::probe::Probe;

    fn name(text: &str) -> KeyName {
        KeyName::parse(text).unwrap()
    }

    fn check(state: KeyState, reminder: Option<Reminder>) -> SessionCheck {
        SessionCheck {
            state,
            reminder,
            probed: Some(Probe::Valid),
            expires: Date::parse("2026-12-11"),
        }
    }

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

    #[test]
    fn key_lines_name_the_key_and_flag_problems() {
        let text = t();
        let school = name("school");
        assert_eq!(
            key_line(KeySource::Flag, Some(&school), None),
            fill(text.tray_key_named, &[("name", "school")])
        );
        assert_eq!(
            key_line(KeySource::Default, Some(&school), Some(KeyState::Valid)),
            fill(text.tray_key_named, &[("name", "school")])
        );
        assert_eq!(
            key_line(KeySource::Flag, Some(&school), Some(KeyState::Rejected)),
            fill(
                text.tray_key_named_state,
                &[
                    ("name", "school"),
                    ("state", &KeyState::Rejected.label(text))
                ]
            )
        );
        assert_eq!(
            key_line(KeySource::ClientEnv, None, None),
            text.tray_key_client_env
        );
        assert_eq!(
            key_line(KeySource::Registry, None, None),
            text.tray_key_registry
        );
        assert_eq!(key_line(KeySource::Unset, None, None), text.tray_key_none);
    }

    #[test]
    fn notices_cover_rejection_expiry_and_reminders() {
        let text = t();
        let school = name("school");
        let rejected = key_notice(&school, &check(KeyState::Rejected, None)).unwrap();
        assert_eq!(
            rejected.title,
            fill(text.notice_key_rejected_title, &[("name", "school")])
        );
        assert_eq!(rejected.action, NoticeAction::Manager);
        let expired = key_notice(&school, &check(KeyState::Expired, None)).unwrap();
        assert_eq!(
            expired.title,
            fill(text.notice_key_expired_title, &[("name", "school")])
        );
        let soon = key_notice(
            &school,
            &check(KeyState::Expiring(3), Some(Reminder::Days3)),
        )
        .unwrap();
        assert_eq!(
            soon.body,
            fill(
                text.notice_key_expiring_body,
                &[("date", "2026-12-11"), ("days", "3")]
            )
        );
        let today = key_notice(
            &school,
            &check(KeyState::Expiring(0), Some(Reminder::Today)),
        )
        .unwrap();
        assert_eq!(
            today.title,
            fill(text.notice_key_today_title, &[("name", "school")])
        );
        assert_eq!(
            key_notice(&school, &check(KeyState::Expiring(3), None)),
            None
        );
        assert_eq!(key_notice(&school, &check(KeyState::Valid, None)), None);
    }

    #[test]
    fn worker_environment_always_carries_the_resolved_key() {
        fn key_env(command: &Command) -> Option<Option<String>> {
            command
                .get_envs()
                .find(|(name, _)| *name == resolve::VARIABLE)
                .map(|(_, value)| value.map(|value| value.to_string_lossy().into_owned()))
        }
        let secret = Secret::from_input("gputw_live_flag1111").unwrap();
        let mut command = Command::new("node.exe");
        command.env(resolve::VARIABLE, "gputw_live_inherited9999");
        apply_worker_env(&mut command, Some(&secret));
        assert_eq!(
            key_env(&command),
            Some(Some("gputw_live_flag1111".to_owned()))
        );
        let mut command = Command::new("node.exe");
        apply_worker_env(&mut command, None);
        assert_eq!(key_env(&command), Some(None));
        assert!(command
            .get_envs()
            .any(|(name, value)| name == "NODE_OPTIONS" && value.is_none()));
    }

    #[test]
    fn refusals_explain_the_fix() {
        let text = t();
        let missing = refusal_notice(&ResolveError::Missing(name("school")));
        assert_eq!(
            missing.body,
            fill(text.notice_key_missing_body, &[("name", "school")])
        );
        let unreadable = refusal_notice(&ResolveError::Unreadable(
            name("school"),
            io::Error::from_raw_os_error(1312),
        ));
        assert_eq!(
            unreadable.title,
            fill(text.notice_vault_title, &[("name", "school")])
        );
        assert_eq!(unreadable.body, text.notice_vault_body);
        let damaged = refusal_notice(&ResolveError::Unreadable(
            name("school"),
            io::Error::other("stored key is not valid UTF-16"),
        ));
        assert_eq!(
            damaged.title,
            fill(text.notice_vault_title, &[("name", "school")])
        );
        assert_eq!(
            damaged.body,
            fill(text.notice_key_unreadable_body, &[("name", "school")])
        );
    }

    #[test]
    fn only_reminder_notices_claim_the_reminder() {
        assert_eq!(
            notice_reminder(&check(KeyState::Rejected, Some(Reminder::Days3))),
            None
        );
        assert_eq!(
            notice_reminder(&check(KeyState::Expired, Some(Reminder::Today))),
            None
        );
        assert_eq!(
            notice_reminder(&check(KeyState::Expiring(3), Some(Reminder::Days3))),
            Some(Reminder::Days3)
        );
        assert_eq!(
            notice_reminder(&check(KeyState::Expiring(0), Some(Reminder::Today))),
            Some(Reminder::Today)
        );
        assert_eq!(
            notice_reminder(&check(KeyState::Valid, Some(Reminder::Days14))),
            None
        );
        assert_eq!(notice_reminder(&check(KeyState::Expiring(3), None)), None);
    }

    #[test]
    fn notices_past_the_window_show_alone_unless_they_carry_a_reminder() {
        let notice = key_notice(&name("school"), &check(KeyState::Rejected, None)).unwrap();
        let rejected = PendingNotice {
            notice: notice.clone(),
            deadline: Instant::now(),
            reminder: None,
        };
        assert!(rejected.shows_alone_when_late());
        let reminder = PendingNotice {
            notice,
            deadline: Instant::now(),
            reminder: Some((name("school"), Reminder::Days3)),
        };
        assert!(!reminder.shows_alone_when_late());
    }
}
