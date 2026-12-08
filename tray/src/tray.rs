use crate::updates::{self, Cache, Report, Source};
use std::cell::{Cell, RefCell};
use std::io;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{SetEvent, WaitForSingleObject};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const TRAY_MESSAGE: u32 = WM_APP + 1;
const UPDATE_READY: u32 = WM_APP + 2;
const NIN_KEYSELECT: u32 = NIN_SELECT | NINF_KEY;
const EXIT: usize = 1;
const CHECK_UPDATES: usize = 2;
const RELEASE_NOTES: usize = 3;
const MENU_TIMER: usize = 1;
const UPDATE_TIMER: usize = 2;
const STARTING_ICON: u16 = 102;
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
        shown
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
            "MCP 已連線"
        } else {
            "MCP 連線中"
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
            show_update_notice(window, "無法檢查官方更新", "請稍後再試。");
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
        match report {
            Ok(report) => {
                let mut notified = false;
                if manual || cache.newly_available(&report) {
                    let title =
                        if report.repo.available().is_some() || report.mcp.available().is_some() {
                            "GPUtw 有官方更新"
                        } else {
                            "GPUtw 官方版本"
                        };
                    let repo = source_message("官方專案", "v", &report.repo);
                    let mcp = source_message("官方 MCP", "", &report.mcp);
                    notified = show_update_notice(window, title, &format!("{repo}\n{mcp}"));
                }
                cache.record(notified.then_some(&report));
            }
            Err(_) => {
                if manual {
                    show_update_notice(window, "無法檢查官方更新", "無法讀取套件內的版本資料。");
                }
                cache.record(None);
            }
        }
    }

    fn menu(&self, window: HWND, position: Option<POINT>) {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, wide(self.label()).as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(
                menu,
                MF_STRING,
                CHECK_UPDATES,
                wide("檢查官方更新").as_ptr(),
            );
            AppendMenuW(
                menu,
                MF_STRING,
                RELEASE_NOTES,
                wide("官方發行紀錄").as_ptr(),
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(menu, MF_STRING, EXIT, wide("關閉 GPUtw MCP").as_ptr());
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
                    RELEASE_NOTES => open_releases(window),
                    EXIT => self.request_close(),
                    _ => {}
                }
            }
            PostMessageW(window, WM_NULL, 0, 0);
            DestroyMenu(menu);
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

fn icon_data(window: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        ..Default::default()
    }
}

fn source_message(label: &str, prefix: &str, source: &Source) -> String {
    let current = source.current;
    match &source.latest {
        Ok(latest) if *latest == current => format!("{label} {prefix}{current}（最新版）"),
        Ok(latest) => format!("{label} {prefix}{current}，上游 {prefix}{latest}"),
        Err(_) => format!("{label} {prefix}{current}，無法查詢"),
    }
}

fn show_update_notice(window: HWND, title: &str, message: &str) -> bool {
    let mut data = icon_data(window);
    data.uFlags = NIF_INFO;
    data.dwInfoFlags = NIIF_INFO;
    for (target, value) in data.szInfoTitle.iter_mut().zip(title.encode_utf16()) {
        *target = value;
    }
    for (target, value) in data.szInfo.iter_mut().zip(message.encode_utf16()) {
        *target = value;
    }
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) != 0 }
}

fn open_releases(window: HWND) {
    unsafe {
        ShellExecuteW(
            window,
            wide("open").as_ptr(),
            wide(updates::RELEASE_URL).as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
    }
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
        UPDATE_READY => notification.finish_check(window),
        TRAY_MESSAGE => {
            let event = lparam as u32 & 0xffff;
            if event == NIN_BALLOONUSERCLICK {
                open_releases(window);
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
        WM_DESTROY => unsafe {
            KillTimer(window, UPDATE_TIMER);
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

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub fn show_usage() {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide("請將本程式設為 MCP 用戶端的命令，參數填入 --stdio。\n用戶端連線時會自動顯示 GPUtw 通知圖示。").as_ptr(),
            wide("GPUtw MCP").as_ptr(),
            MB_ICONINFORMATION,
        );
    }
}

fn small_icon(instance: HINSTANCE, resource_id: u16) -> HICON {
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
