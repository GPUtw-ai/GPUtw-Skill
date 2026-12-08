use std::cell::Cell;
use std::io;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{SetEvent, WaitForSingleObject};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const TRAY_MESSAGE: u32 = WM_APP + 1;
const NIN_KEYSELECT: u32 = NIN_SELECT | NINF_KEY;
const EXIT: usize = 1;
const MENU_TIMER: usize = 1;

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
}

impl Tray {
    pub fn new(class_name: &str, lifetime: Lifetime) -> io::Result<Self> {
        let mut notification = Box::new(Notification {
            lifetime,
            icons: [[226, 155, 31], [0, 158, 104]].map(status_icon),
            ready: Cell::new(false),
            shown: Cell::new(None),
            taskbar_created: unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) },
        });
        if notification.icons.iter().any(|icon| icon.is_null()) {
            return Err(io::Error::last_os_error());
        }
        let class_name = wide(class_name);
        let window = unsafe {
            let instance = GetModuleHandleW(null());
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
        self.notification.render(self.window)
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

    fn menu(&self, window: HWND, position: Option<POINT>) {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, wide(self.label()).as_ptr());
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
                if command as usize == EXIT {
                    self.request_close();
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
        TRAY_MESSAGE => {
            let event = lparam as u32 & 0xffff;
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
        WM_DESTROY => unsafe {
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

fn status_icon(rgb: [u8; 3]) -> HICON {
    // A 32-bit DIB with an alpha channel and a 1-bit AND mask.
    const SIDE: i32 = 32;
    let mut dib = Vec::new();
    for value in [40, SIDE, SIDE * 2] {
        dib.extend(value.to_le_bytes());
    }
    dib.extend(1u16.to_le_bytes());
    dib.extend(32u16.to_le_bytes());
    dib.resize(40, 0);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let radius = (f64::from(x) - 15.5).hypot(f64::from(y) - 15.5);
            let alpha = ((13.5 - radius).clamp(0.0, 1.0) * 255.0) as u8;
            let [r, g, b] = if radius > 10.8 { [245, 247, 250] } else { rgb };
            dib.extend([b, g, r, alpha]);
        }
    }
    dib.resize(dib.len() + 4 * SIDE as usize, 0);
    unsafe { CreateIconFromResourceEx(dib.as_ptr(), dib.len() as u32, 1, 0x00030000, 16, 16, 0) }
}
