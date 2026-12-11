//! Balloon notices, shown through this group's notification-area icon.

use crate::connections::is_bidi_control;
use crate::launch;
use crate::tray::{dispatch_messages, icon_data, show_balloon, small_icon, STARTING_ICON};
use crate::win::{wide, window_is_ours};
use std::cell::Cell;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// `dwData` that marks a GPUtw notice in WM_COPYDATA.
pub const COPYDATA_ID: usize = 0x4750_5457;
pub const MAX_NOTICE_BYTES: usize = 4_096;
const NOTICE_MESSAGE: u32 = WM_APP + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeAction {
    Nothing,
    Releases,
    Manager,
    /// Opens the GPUtw status page in the announcement language.
    Status,
}

impl NoticeAction {
    fn code(self) -> u16 {
        match self {
            NoticeAction::Nothing => 0,
            NoticeAction::Releases => 1,
            NoticeAction::Manager => 2,
            NoticeAction::Status => 3,
        }
    }

    fn from_code(code: u16) -> Option<Self> {
        match code {
            0 => Some(NoticeAction::Nothing),
            1 => Some(NoticeAction::Releases),
            2 => Some(NoticeAction::Manager),
            3 => Some(NoticeAction::Status),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub title: String,
    pub body: String,
    pub action: NoticeAction,
    pub warning: bool,
}

impl Notice {
    /// `[action, warning, title…, 0, body…]`, capped at MAX_NOTICE_BYTES.
    pub fn encode(&self) -> Vec<u16> {
        let mut units = vec![self.action.code(), u16::from(self.warning)];
        units.extend(self.title.encode_utf16());
        units.push(0);
        units.extend(self.body.encode_utf16());
        units.truncate(MAX_NOTICE_BYTES / 2);
        units
    }

    pub fn decode(units: &[u16]) -> Option<Self> {
        let (&action, rest) = units.split_first()?;
        let (&warning, rest) = rest.split_first()?;
        let split = rest.iter().position(|&unit| unit == 0)?;
        Some(Self {
            title: clean(&String::from_utf16_lossy(&rest[..split])),
            body: clean(&String::from_utf16_lossy(&rest[split + 1..])),
            action: NoticeAction::from_code(action)?,
            warning: warning != 0,
        })
    }
}

fn clean(text: &str) -> String {
    text.chars()
        .filter(|&c| c == '\n' || !(c.is_control() || is_bidi_control(c)))
        .collect()
}

/// Hands the notice to this group's tray window, which may belong to another session.
pub fn deliver(window_class: &str, notice: &Notice) -> bool {
    let class = wide(window_class);
    let window = unsafe { FindWindowW(class.as_ptr(), null()) };
    // Window classes are not securable: another account on this desktop could register
    // ours and collect key names and states.
    if window.is_null() || !window_is_ours(window) {
        return false;
    }
    let units = notice.encode();
    let copy = COPYDATASTRUCT {
        dwData: COPYDATA_ID,
        cbData: (units.len() * 2) as u32,
        lpData: units.as_ptr().cast_mut().cast(),
    };
    let mut result = 0;
    let sent = unsafe {
        SendMessageTimeoutW(
            window,
            WM_COPYDATA,
            0,
            (&raw const copy) as LPARAM,
            SMTO_ABORTIFHUNG,
            2_000,
            &mut result,
        )
    };
    sent != 0 && result != 0
}

thread_local! {
    static BALLOON_EVENT: Cell<u32> = const { Cell::new(0) };
}

/// Shows a notice with a temporary icon when no tray icon exists, for up to `limit`.
pub fn show_alone(notice: &Notice, limit: Duration) {
    let class = wide("GPUtwMcpNotice");
    let instance = unsafe { GetModuleHandleW(null()) };
    let window = unsafe {
        let definition = WNDCLASSW {
            lpfnWndProc: Some(notice_proc),
            hInstance: instance,
            lpszClassName: class.as_ptr(),
            ..Default::default()
        };
        RegisterClassW(&definition);
        CreateWindowExW(
            0,
            class.as_ptr(),
            class.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        )
    };
    if window.is_null() {
        return;
    }
    let icon = small_icon(instance, STARTING_ICON);
    let mut data = icon_data(window);
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = NOTICE_MESSAGE;
    data.hIcon = icon;
    let tip = wide("GPUtw MCP");
    data.szTip[..tip.len()].copy_from_slice(&tip);
    unsafe {
        if Shell_NotifyIconW(NIM_ADD, &data) != 0 {
            BALLOON_EVENT.with(|event| event.set(0));
            if show_balloon(window, notice) {
                let deadline = Instant::now() + limit;
                loop {
                    let event = BALLOON_EVENT.with(Cell::get);
                    if event == NIN_BALLOONUSERCLICK {
                        launch::act(notice.action);
                        break;
                    }
                    if matches!(event, NIN_BALLOONTIMEOUT | NIN_BALLOONHIDE) {
                        break;
                    }
                    let left = deadline.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        break;
                    }
                    MsgWaitForMultipleObjects(
                        0,
                        null(),
                        0,
                        left.as_millis().max(1) as u32,
                        QS_ALLINPUT,
                    );
                    dispatch_messages();
                }
            }
            Shell_NotifyIconW(NIM_DELETE, &icon_data(window));
        }
        DestroyWindow(window);
        if !icon.is_null() {
            DestroyIcon(icon);
        }
    }
}

unsafe extern "system" fn notice_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == NOTICE_MESSAGE {
        BALLOON_EVENT.with(|event| event.set(lparam as u32 & 0xffff));
        return 0;
    }
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notices_survive_encoding() {
        let notice = Notice {
            title: "金鑰「school」無效".into(),
            body: "第一行\n第二行".into(),
            action: NoticeAction::Manager,
            warning: true,
        };
        assert_eq!(Notice::decode(&notice.encode()), Some(notice));
    }

    #[test]
    fn decoding_rejects_malformed_data_and_strips_controls() {
        assert_eq!(Notice::decode(&[]), None);
        assert_eq!(Notice::decode(&[9, 0, 65, 0, 66]), None);
        assert_eq!(Notice::decode(&[1, 0, 65, 66]), None);
        let units: Vec<u16> = [2, 0]
            .into_iter()
            .chain("A\u{202E}B\u{7}".encode_utf16())
            .chain([0])
            .chain("C".encode_utf16())
            .collect();
        let notice = Notice::decode(&units).unwrap();
        assert_eq!((notice.title.as_str(), notice.body.as_str()), ("AB", "C"));
    }

    #[test]
    fn long_notices_are_capped() {
        let notice = Notice {
            title: "t".into(),
            body: "b".repeat(5_000),
            action: NoticeAction::Nothing,
            warning: false,
        };
        assert!(notice.encode().len() * 2 <= MAX_NOTICE_BYTES);
    }

    #[test]
    fn status_page_notices_survive_encoding() {
        let notice = Notice {
            title: "GPUtw 平台狀態：效能降低".into(),
            body: "受影響的服務：SSH".into(),
            action: NoticeAction::Status,
            warning: true,
        };
        assert_eq!(Notice::decode(&notice.encode()), Some(notice));
    }
}
