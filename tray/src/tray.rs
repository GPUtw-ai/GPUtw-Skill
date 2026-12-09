use crate::data::DataDir;
use crate::lang;
use crate::launch;
use crate::notice::{Notice, NoticeAction, COPYDATA_ID, MAX_NOTICE_BYTES};
use crate::platform::memory::{Memory, Stored};
use crate::platform::present::{announcements_line, menu_label, status_line};
use crate::platform::source::GpuTwStatus;
use crate::platform::{self, Check, Tracker};
use crate::text::{fill, t, Text};
use crate::updates::{self, Cache, Report, Source, RELEASE_URL};
use crate::win::wide;
use std::cell::{Cell, RefCell};
use std::io;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::slice;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{SetEvent, WaitForSingleObject};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const TRAY_MESSAGE: u32 = WM_APP + 1;
const UPDATE_READY: u32 = WM_APP + 2;
const STATUS_READY: u32 = WM_APP + 3;
const NIN_KEYSELECT: u32 = NIN_SELECT | NINF_KEY;
const EXIT: usize = 1;
const CHECK_UPDATES: usize = 2;
const RELEASE_NOTES: usize = 3;
const MANAGE: usize = 4;
const STATUS_PAGE: usize = 5;
const MENU_TIMER: usize = 1;
const UPDATE_TIMER: usize = 2;
const STATUS_TIMER: usize = 3;
/// One-shot: the first platform poll, and a poll whose notice waited for another balloon.
const STATUS_SOON_TIMER: usize = 4;
const STATUS_SOON_MS: u32 = 20_000;
/// `balloon` holds only the latest click action, so a platform notice waits this long after
/// another balloon (a key notice or an update) before it takes that action over.
const BALLOON_GAP: Duration = Duration::from_secs(20);
pub(crate) const STARTING_ICON: u16 = 102;
const CONNECTED_ICON: u16 = 103;

struct CheckResult {
    cache: Cache,
    report: Option<io::Result<Report>>,
}

struct PendingCheck {
    result: Receiver<CheckResult>,
    manual: bool,
}

pub struct Lifetime {
    pub quit: HANDLE,
    pub client_closed: HANDLE,
    pub child: HANDLE,
}

pub struct Tray {
    window: HWND,
    notification: Box<Notification>,
}

struct Notification {
    lifetime: Lifetime,
    icons: [HICON; 2],
    ready: Cell<bool>,
    shown: Cell<Option<bool>>,
    taskbar_created: u32,
    updates_timer_started: Cell<bool>,
    update_check: RefCell<Option<PendingCheck>>,
    key_line: RefCell<String>,
    balloon: Cell<NoticeAction>,
    /// When a balloon was last shown, so a platform notice does not take over its click
    /// action while it is still current.
    last_balloon: Cell<Option<Instant>>,
    status_timer_started: Cell<bool>,
    platform: RefCell<Tracker>,
    /// The poll result and whether `platform-status.json` could be used for it.
    status_check: RefCell<Option<Receiver<(Check, bool)>>>,
}

impl Tray {
    pub fn new(class_name: &str, lifetime: Lifetime) -> io::Result<Self> {
        let instance = unsafe { GetModuleHandleW(null()) };
        let mut notification = Box::new(Notification {
            lifetime,
            icons: [STARTING_ICON, CONNECTED_ICON].map(|id| small_icon(instance, id)),
            ready: Cell::new(false),
            shown: Cell::new(None),
            taskbar_created: unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) },
            updates_timer_started: Cell::new(false),
            update_check: RefCell::new(None),
            key_line: RefCell::new(String::new()),
            balloon: Cell::new(NoticeAction::Nothing),
            last_balloon: Cell::new(None),
            status_timer_started: Cell::new(false),
            platform: RefCell::new(Tracker::default()),
            status_check: RefCell::new(None),
        });
        if notification.icons.iter().any(|icon| icon.is_null()) {
            return Err(io::Error::last_os_error());
        }
        let class_name = wide(class_name);
        let window = unsafe {
            let class = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: instance,
                lpszClassName: class_name.as_ptr(),
                ..Default::default()
            };
            if RegisterClassW(&class) == 0 {
                return Err(io::Error::last_os_error());
            }
            CreateWindowExW(
                0,
                class_name.as_ptr(),
                wide("GPUtw MCP").as_ptr(),
                0,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                instance,
                (&mut *notification as *mut Notification).cast(),
            )
        };
        if window.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            window,
            notification,
        })
    }

    pub fn refresh(&self, ready: bool) -> bool {
        self.notification.ready.set(ready);
        let shown = self.notification.render(self.window);
        if shown && ready && !self.notification.updates_timer_started.replace(true) {
            self.notification.begin_check(self.window, false);
            unsafe { SetTimer(self.window, UPDATE_TIMER, updates::TIMER_INTERVAL_MS, None) };
        }
        // Only the process that owns the icon polls the platform status: shortly after it
        // takes the icon, so key and update notices go first, then every 10 minutes. Test
        // groups stay offline, like the automatic update check.
        if shown
            && updates::automatic_checks_enabled()
            && !self.notification.status_timer_started.replace(true)
        {
            unsafe {
                SetTimer(self.window, STATUS_SOON_TIMER, STATUS_SOON_MS, None);
                SetTimer(self.window, STATUS_TIMER, platform::POLL_INTERVAL_MS, None);
            }
        }
        shown
    }

    /// The grayed menu line that names the key this connection uses.
    pub fn set_key_line(&self, line: String) {
        *self.notification.key_line.borrow_mut() = line;
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.window) };
    }
}

impl Notification {
    fn label(&self) -> &'static str {
        if self.ready.get() {
            t().tray_connected
        } else {
            t().tray_connecting
        }
    }

    fn render(&self, window: HWND) -> bool {
        let ready = self.ready.get();
        if self.shown.get() == Some(ready) {
            return true;
        }
        let mut data = icon_data(window);
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP;
        data.uCallbackMessage = TRAY_MESSAGE;
        data.hIcon = self.icons[usize::from(ready)];
        let tip = wide(&format!("GPUtw · {}", self.label()));
        data.szTip[..tip.len()].copy_from_slice(&tip);
        unsafe {
            let command = if self.shown.get().is_some() {
                NIM_MODIFY
            } else {
                NIM_ADD
            };
            if Shell_NotifyIconW(command, &data) == 0 {
                self.shown.set(None);
                return false;
            }
            if command == NIM_ADD {
                data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
                Shell_NotifyIconW(NIM_SETVERSION, &data);
            }
        }
        self.shown.set(Some(ready));
        true
    }

    fn request_close(&self) {
        unsafe {
            SetEvent(self.lifetime.quit);
            EndMenu();
        }
    }

    fn show(&self, window: HWND, notice: &Notice) -> bool {
        let shown = show_balloon(window, notice);
        if shown {
            self.balloon.set(notice.action);
            self.last_balloon.set(Some(Instant::now()));
        }
        shown
    }

    fn update_notice(&self, window: HWND, title: &str, body: String) -> bool {
        self.show(
            window,
            &Notice {
                title: title.to_owned(),
                body,
                action: NoticeAction::Releases,
                warning: false,
            },
        )
    }

    fn begin_check(&self, window: HWND, manual: bool) {
        if !manual && !updates::automatic_checks_enabled() {
            return;
        }
        let mut pending = self.update_check.borrow_mut();
        if let Some(task) = pending.as_mut() {
            task.manual |= manual;
            return;
        }
        let (sender, result) = mpsc::channel();
        let window_id = window as usize;
        let launch = thread::Builder::new()
            .name("GPUtw upstream check".into())
            .spawn(move || {
                let cache = Cache::load();
                let report = (manual || cache.is_due()).then(updates::check);
                if sender.send(CheckResult { cache, report }).is_ok() {
                    unsafe { PostMessageW(window_id as HWND, UPDATE_READY, 0, 0) };
                }
            });
        if launch.is_ok() {
            *pending = Some(PendingCheck { result, manual });
        } else if manual {
            drop(pending);
            let text = t();
            self.update_notice(
                window,
                text.update_check_failed,
                text.update_try_later.to_owned(),
            );
        }
    }

    fn finish_check(&self, window: HWND) {
        let (result, manual) = {
            let mut pending = self.update_check.borrow_mut();
            let Some(task) = pending.as_ref() else {
                return;
            };
            let result = match task.result.try_recv() {
                Ok(result) => Some(result),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => None,
            };
            let manual = task.manual;
            *pending = None;
            (result, manual)
        };
        let Some(CheckResult { mut cache, report }) = result else {
            return;
        };
        let Some(report) = report else {
            if manual {
                self.begin_check(window, true);
            }
            return;
        };
        let text = t();
        match report {
            Ok(report) => {
                let mut notified = false;
                if manual || cache.newly_available(&report) {
                    let title =
                        if report.repo.available().is_some() || report.mcp.available().is_some() {
                            text.update_available
                        } else {
                            text.update_versions
                        };
                    let repo = source_message(text.update_repo_label, "v", &report.repo);
                    let mcp = source_message(text.update_mcp_label, "", &report.mcp);
                    notified = self.update_notice(window, title, format!("{repo}\n{mcp}"));
                }
                cache.record(notified.then_some(&report));
            }
            Err(_) => {
                if manual {
                    self.update_notice(
                        window,
                        text.update_check_failed,
                        text.update_pins_unreadable.to_owned(),
                    );
                }
                cache.record(None);
            }
        }
    }

    fn menu(&self, window: HWND, position: Option<POINT>) {
        let text = t();
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, wide(self.label()).as_ptr());
            let key_line = self.key_line.borrow().clone();
            if !key_line.is_empty() {
                AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, wide(&key_line).as_ptr());
            }
            AppendMenuW(menu, MF_STRING, MANAGE, wide(text.menu_manage).as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            if self.append_platform(menu, text) {
                AppendMenuW(menu, MF_SEPARATOR, 0, null());
            }
            AppendMenuW(
                menu,
                MF_STRING,
                CHECK_UPDATES,
                wide(text.menu_check_updates).as_ptr(),
            );
            AppendMenuW(
                menu,
                MF_STRING,
                RELEASE_NOTES,
                wide(text.menu_release_notes).as_ptr(),
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(menu, MF_STRING, EXIT, wide(text.menu_exit).as_ptr());
            let point = position.unwrap_or_else(|| {
                let mut point = POINT::default();
                GetCursorPos(&mut point);
                point
            });
            SetForegroundWindow(window);

            // The popup runs its own message loop. Let session shutdown dismiss it.
            if SetTimer(window, MENU_TIMER, 125, None) != 0 {
                let command = TrackPopupMenu(
                    menu,
                    TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
                    point.x,
                    point.y,
                    0,
                    window,
                    null(),
                );
                KillTimer(window, MENU_TIMER);
                match command as usize {
                    CHECK_UPDATES => self.begin_check(window, true),
                    RELEASE_NOTES => launch::open_url(RELEASE_URL),
                    MANAGE => launch::act(NoticeAction::Manager),
                    STATUS_PAGE => launch::act(NoticeAction::Status),
                    EXIT => self.request_close(),
                    _ => {}
                }
            }
            PostMessageW(window, WM_NULL, 0, 0);
            DestroyMenu(menu);
        }
    }

    /// WM_COPYDATA from a launcher in this group. The data is copied out before use.
    fn receive(&self, window: HWND, lparam: LPARAM) -> bool {
        let copy = unsafe { &*(lparam as *const COPYDATASTRUCT) };
        let bytes = copy.cbData as usize;
        if copy.dwData != COPYDATA_ID
            || copy.lpData.is_null()
            || bytes > MAX_NOTICE_BYTES
            || !bytes.is_multiple_of(2)
        {
            return false;
        }
        let raw = unsafe { slice::from_raw_parts(copy.lpData.cast::<u8>(), bytes) };
        let units: Vec<u16> = raw
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        Notice::decode(&units).is_some_and(|notice| self.show(window, &notice))
    }

    /// Adds the platform status line and the announcements submenu, and returns whether it
    /// added anything. Nothing shows until a poll has read the documents. Every item opens
    /// the status page.
    fn append_platform(&self, menu: HMENU, text: &Text) -> bool {
        let view = self.platform.borrow().view().clone();
        let mut added = false;
        unsafe {
            // `Some(None)` is a `nodata` status: no line rather than an old level.
            if let Some(Some(level)) = view.level {
                let line = wide(&status_line(level, text));
                AppendMenuW(menu, MF_STRING, STATUS_PAGE, line.as_ptr());
                added = true;
            }
            if let Some(titles) = view.titles.filter(|titles| !titles.is_empty()) {
                let submenu = CreatePopupMenu();
                if !submenu.is_null() {
                    for title in &titles {
                        let label = wide(&menu_label(title));
                        AppendMenuW(submenu, MF_STRING, STATUS_PAGE, label.as_ptr());
                    }
                    let label = wide(&announcements_line(titles.len(), text));
                    if AppendMenuW(menu, MF_POPUP, submenu as usize, label.as_ptr()) == 0 {
                        DestroyMenu(submenu);
                    } else {
                        added = true;
                    }
                }
            }
        }
        added
    }

    /// Reads the platform status on a background thread. At most one poll runs at a time.
    fn begin_status(&self, window: HWND) {
        let mut pending = self.status_check.borrow_mut();
        if pending.is_some() {
            return;
        }
        let previous = self.platform.borrow().previous();
        let (sender, result) = mpsc::channel();
        let window_id = window as usize;
        let launch = thread::Builder::new()
            .name("GPUtw platform status".into())
            .spawn(move || {
                // Only a missing file is a first run. A file that exists but cannot be read
                // right now would otherwise notify old important announcements again.
                let (previous, remembered) = match previous {
                    Some(memory) => (Some(memory), true),
                    None => match DataDir::user().map(|dir| Memory::load(&dir)) {
                        Ok(Stored::Found(memory)) => (Some(memory), true),
                        Ok(Stored::Missing) => (None, true),
                        Ok(Stored::Unreadable) | Err(_) => (None, false),
                    },
                };
                let check =
                    platform::check(&GpuTwStatus, previous.as_ref(), lang::content_lang(), t());
                if sender.send((check, remembered)).is_ok() {
                    unsafe { PostMessageW(window_id as HWND, STATUS_READY, 0, 0) };
                }
            });
        if launch.is_ok() {
            *pending = Some(result);
        }
    }

    fn finish_status(&self, window: HWND) {
        let received = {
            let mut pending = self.status_check.borrow_mut();
            let Some(result) = pending.as_ref() else {
                return;
            };
            let received = match result.try_recv() {
                Ok(received) => Some(received),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => None,
            };
            *pending = None;
            received
        };
        let Some((check, remembered)) = received else {
            return;
        };
        let recent = self
            .last_balloon
            .get()
            .is_some_and(|shown| shown.elapsed() < BALLOON_GAP);
        if remembered && check.notice.is_some() && recent {
            // Another balloon is still current. Update the menu now and notify shortly.
            self.platform.borrow_mut().accept(check, false);
            unsafe { SetTimer(window, STATUS_SOON_TIMER, STATUS_SOON_MS, None) };
            return;
        }
        // Show before saving: a notice Windows did not take is tried again at the next poll.
        // Without a usable `platform-status.json`, only the menu is updated and nothing is
        // notified or saved; the next poll reads the file again.
        let delivered = remembered
            && check
                .notice
                .as_ref()
                .is_none_or(|notice| self.show(window, notice));
        let saved = self.platform.borrow_mut().accept(check, delivered);
        if let (Some(memory), Ok(dir)) = (saved, DataDir::user()) {
            let _ = memory.save(&dir);
        }
    }
}

impl Drop for Notification {
    fn drop(&mut self) {
        for icon in self.icons.into_iter().filter(|icon| !icon.is_null()) {
            unsafe { DestroyIcon(icon) };
        }
    }
}

pub(crate) fn icon_data(window: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        ..Default::default()
    }
}

fn source_message(label: &str, prefix: &str, source: &Source) -> String {
    let text = t();
    let version = format!("{prefix}{}", source.current);
    match &source.latest {
        Ok(latest) if *latest == source.current => fill(
            text.update_latest,
            &[("label", label), ("version", &version)],
        ),
        Ok(latest) => fill(
            text.update_newer,
            &[
                ("label", label),
                ("version", &version),
                ("latest", &format!("{prefix}{latest}")),
            ],
        ),
        Err(_) => fill(
            text.update_unknown,
            &[("label", label), ("version", &version)],
        ),
    }
}

/// Shows a balloon on an icon that is already registered. Text is cut to the buffer size
/// and always keeps its terminating NUL.
pub(crate) fn show_balloon(window: HWND, notice: &Notice) -> bool {
    let mut data = icon_data(window);
    data.uFlags = NIF_INFO;
    data.dwInfoFlags = if notice.warning {
        NIIF_WARNING
    } else {
        NIIF_INFO
    };
    let title_room = data.szInfoTitle.len() - 1;
    for (target, value) in data.szInfoTitle[..title_room]
        .iter_mut()
        .zip(notice.title.encode_utf16())
    {
        *target = value;
    }
    let body_room = data.szInfo.len() - 1;
    for (target, value) in data.szInfo[..body_room]
        .iter_mut()
        .zip(notice.body.encode_utf16())
    {
        *target = value;
    }
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) != 0 }
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        let create = unsafe { &*(lparam as *const CREATESTRUCTW) };
        unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, create.lpCreateParams as isize) };
    }
    let pointer = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as *const Notification;
    let Some(notification) = (unsafe { pointer.as_ref() }) else {
        return unsafe { DefWindowProcW(window, message, wparam, lparam) };
    };
    match message {
        WM_CLOSE => notification.request_close(),
        WM_COPYDATA => return LRESULT::from(notification.receive(window, lparam)),
        UPDATE_READY => notification.finish_check(window),
        STATUS_READY => notification.finish_status(window),
        TRAY_MESSAGE => {
            let event = lparam as u32 & 0xffff;
            if event == NIN_BALLOONUSERCLICK {
                launch::act(notification.balloon.replace(NoticeAction::Nothing));
            }
            if matches!(
                event,
                WM_CONTEXTMENU | WM_RBUTTONUP | NIN_SELECT | NIN_KEYSELECT
            ) {
                let position = (event != WM_RBUTTONUP).then_some(POINT {
                    x: i32::from(wparam as i16),
                    y: i32::from((wparam >> 16) as i16),
                });
                notification.menu(window, position);
            }
        }
        WM_TIMER if wparam == MENU_TIMER => {
            let lifetime = &notification.lifetime;
            if [lifetime.quit, lifetime.client_closed, lifetime.child]
                .iter()
                .any(|handle| unsafe { WaitForSingleObject(*handle, 0) == WAIT_OBJECT_0 })
            {
                unsafe { EndMenu() };
            }
        }
        WM_TIMER if wparam == UPDATE_TIMER => notification.begin_check(window, false),
        WM_TIMER if wparam == STATUS_TIMER => notification.begin_status(window),
        WM_TIMER if wparam == STATUS_SOON_TIMER => {
            unsafe { KillTimer(window, STATUS_SOON_TIMER) };
            notification.begin_status(window);
        }
        WM_DESTROY => unsafe {
            KillTimer(window, UPDATE_TIMER);
            KillTimer(window, STATUS_TIMER);
            KillTimer(window, STATUS_SOON_TIMER);
            Shell_NotifyIconW(NIM_DELETE, &icon_data(window));
        },
        WM_NCDESTROY => {
            unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, 0) };
            return unsafe { DefWindowProcW(window, message, wparam, lparam) };
        }
        _ if message == notification.taskbar_created => {
            notification.shown.set(None);
            notification.render(window);
        }
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    0
}

pub fn dispatch_messages() {
    let mut message = MSG::default();
    unsafe {
        while PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

pub(crate) fn small_icon(instance: HINSTANCE, resource_id: u16) -> HICON {
    unsafe {
        LoadImageW(
            instance,
            usize::from(resource_id) as *const u16,
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_DEFAULTCOLOR,
        )
    }
}
