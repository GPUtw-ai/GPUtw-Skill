//! Native Win32 windows for the manager and the CLI's key prompt.

pub mod connect_dialog;
pub mod dialogs;
pub mod form;
pub mod key_dialog;
pub mod list;
pub mod manager;
pub mod skill_tab;

use crate::clock::SystemClock;
use crate::data::DataDir;
use crate::keys::manager::KeyManager;
use crate::keys::probe::GpuTwProber;
use crate::keys::vault::CredentialVault;
use std::io;
use std::mem::size_of;
use std::ptr::{copy_nonoverlapping, null, null_mut};
use std::thread;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::{
    CreateFontIndirectW, DeleteObject, COLOR_BTNFACE, HBRUSH, HFONT,
};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::UI::Controls::{
    InitCommonControlsEx, ICC_DATE_CLASSES, ICC_LINK_CLASS, ICC_LISTVIEW_CLASSES,
    ICC_STANDARD_CLASSES, ICC_TAB_CLASSES, INITCOMMONCONTROLSEX,
};
use windows_sys::Win32::UI::HiDpi::SystemParametersInfoForDpi;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// `CF_UNICODETEXT` from winuser.h; the constant lives in the unused Win32_System_Ole feature.
const CF_UNICODETEXT: u32 = 13;
pub const APP_ICON: u16 = 101;

/// The real Credential Manager and data folder for this test group.
pub struct Services {
    pub vault: CredentialVault,
    pub dir: DataDir,
}

impl Services {
    pub fn open() -> io::Result<Self> {
        Ok(Self {
            vault: CredentialVault::current()?,
            dir: DataDir::user()?,
        })
    }

    pub fn manager(&self) -> KeyManager<'_> {
        KeyManager {
            vault: &self.vault,
            prober: &GpuTwProber,
            clock: &SystemClock,
            dir: &self.dir,
        }
    }
}

pub type WindowProcedure = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

pub fn init() {
    let classes = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_STANDARD_CLASSES
            | ICC_LISTVIEW_CLASSES
            | ICC_TAB_CLASSES
            | ICC_DATE_CLASSES
            | ICC_LINK_CLASS,
    };
    unsafe { InitCommonControlsEx(&classes) };
}

/// The system message font at one DPI.
pub struct Font(HFONT);

impl Font {
    pub fn for_dpi(dpi: u32) -> Self {
        let mut metrics = NONCLIENTMETRICSW {
            cbSize: size_of::<NONCLIENTMETRICSW>() as u32,
            ..Default::default()
        };
        let font = unsafe {
            if SystemParametersInfoForDpi(
                SPI_GETNONCLIENTMETRICS,
                metrics.cbSize,
                (&raw mut metrics).cast(),
                0,
                dpi,
            ) != 0
            {
                CreateFontIndirectW(&metrics.lfMessageFont)
            } else {
                null_mut()
            }
        };
        Self(font)
    }

    pub fn raw(&self) -> HFONT {
        self.0
    }
}

impl Drop for Font {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { DeleteObject(self.0) };
        }
    }
}

/// Converts a length written for 96 DPI.
pub fn scale(value: i32, dpi: u32) -> i32 {
    value * dpi as i32 / 96
}

pub fn register_class(name: &[u16], procedure: WindowProcedure) -> bool {
    unsafe {
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            hIcon: LoadIconW(instance, usize::from(APP_ICON) as *const u16),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE + 1) as usize as HBRUSH,
            lpszClassName: name.as_ptr(),
            ..Default::default()
        };
        RegisterClassW(&class) != 0 || GetLastError() == ERROR_CLASS_ALREADY_EXISTS
    }
}

/// Runs slow work, such as a network probe, while the window keeps painting.
///
/// A WM_QUIT that arrives meanwhile stops the pumping and is posted again once the work is
/// done, so the outer message loop still ends the program.
pub fn busy<T: Send>(owner: HWND, work: impl FnOnce() -> T + Send) -> T {
    thread::scope(|scope| {
        let task = scope.spawn(work);
        unsafe {
            EnableWindow(owner, 0);
            SetCursor(LoadCursorW(null_mut(), IDC_WAIT));
        }
        let mut quit = None;
        while quit.is_none() && !task.is_finished() {
            unsafe { MsgWaitForMultipleObjects(0, null(), 0, 50, QS_ALLINPUT) };
            quit = dispatch_until_quit();
        }
        let result = task.join();
        unsafe {
            EnableWindow(owner, 1);
            SetCursor(LoadCursorW(null_mut(), IDC_ARROW));
            if let Some(code) = quit {
                PostQuitMessage(code);
            }
        }
        result.unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

/// Dispatches queued messages; stops at a WM_QUIT and returns its exit code.
fn dispatch_until_quit() -> Option<i32> {
    let mut message = MSG::default();
    unsafe {
        while PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if message.message == WM_QUIT {
                return Some(message.wParam as i32);
            }
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    None
}

pub fn copy_text(owner: HWND, text: &str) -> bool {
    let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        if OpenClipboard(owner) == 0 {
            return false;
        }
        let mut copied = EmptyClipboard() != 0;
        if copied {
            let memory = GlobalAlloc(GMEM_MOVEABLE, units.len() * 2);
            let target = if memory.is_null() {
                null_mut()
            } else {
                GlobalLock(memory)
            };
            if target.is_null() {
                if !memory.is_null() {
                    GlobalFree(memory);
                }
                copied = false;
            } else {
                copy_nonoverlapping(units.as_ptr(), target.cast::<u16>(), units.len());
                GlobalUnlock(memory);
                if SetClipboardData(CF_UNICODETEXT, memory).is_null() {
                    GlobalFree(memory);
                    copied = false;
                }
            }
        }
        CloseClipboard();
        copied
    }
}

pub fn clear_clipboard(owner: HWND) {
    unsafe {
        if OpenClipboard(owner) != 0 {
            EmptyClipboard();
            CloseClipboard();
        }
    }
}

/// Lines a static control needs, counting CJK characters as two units.
pub fn wrapped_lines(text: &str, units_per_line: usize) -> i32 {
    let per_line = units_per_line.max(1);
    text.split('\n')
        .map(|line| {
            let units: usize = line.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum();
            units.div_ceil(per_line).max(1) as i32
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_scale_with_dpi() {
        assert_eq!(scale(100, 96), 100);
        assert_eq!(scale(100, 144), 150);
        assert_eq!(scale(13, 120), 16);
    }

    #[test]
    fn busy_leaves_a_quit_request_for_the_outer_loop() {
        // A fresh thread has its own message queue, and no window is created.
        let code = thread::spawn(|| {
            unsafe { PostQuitMessage(7) };
            let value = busy(null_mut(), || {
                thread::sleep(std::time::Duration::from_millis(150));
                5
            });
            assert_eq!(value, 5);
            let mut message = MSG::default();
            let found = unsafe { PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) };
            (found != 0 && message.message == WM_QUIT).then_some(message.wParam)
        })
        .join()
        .unwrap();
        assert_eq!(code, Some(7));
    }

    #[test]
    fn wrapped_lines_count_explicit_breaks_and_wide_characters() {
        assert_eq!(wrapped_lines("", 10), 1);
        assert_eq!(wrapped_lines("abcdefghij", 10), 1);
        assert_eq!(wrapped_lines("abcdefghijk", 10), 2);
        assert_eq!(wrapped_lines("金鑰金鑰金", 10), 1);
        assert_eq!(wrapped_lines("金鑰金鑰金鑰", 10), 2);
        assert_eq!(wrapped_lines("a\nb\n", 10), 3);
    }
}
