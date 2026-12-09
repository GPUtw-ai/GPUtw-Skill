//! Child controls positioned in 96-DPI units, and modal forms built from them.

use crate::clock::Date;
use crate::gui::{register_class, scale, Font};
use crate::keys::secret::{zero_wide, Secret};
use crate::win::wide;
use std::cell::{Cell, OnceCell, RefCell};
use std::ptr::{null, null_mut};
use windows_sys::core::PCWSTR;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{
    BST_CHECKED, BST_UNCHECKED, DATETIMEPICK_CLASSW, DTM_GETSYSTEMTIME, DTM_SETSYSTEMTIME,
    DTS_SHORTDATEFORMAT, DTS_SHOWNONE, GDT_NONE, GDT_VALID, WC_BUTTON, WC_COMBOBOXW, WC_EDIT,
    WC_STATIC,
};
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// x, y, width and height at 96 DPI.
pub type Rect = (i32, i32, i32, i32);

const FORM_CLASS: &str = "GPUtwMcpForm";

pub struct Controls {
    pub window: HWND,
    dpi: u32,
    font: Font,
}

impl Controls {
    pub fn new(window: HWND) -> Self {
        let dpi = unsafe { GetDpiForWindow(window) }.max(96);
        Self {
            window,
            dpi,
            font: Font::for_dpi(dpi),
        }
    }

    pub fn dpi(&self) -> u32 {
        self.dpi
    }

    pub fn set_dpi(&mut self, dpi: u32) {
        self.dpi = dpi;
        self.font = Font::for_dpi(dpi);
    }

    pub fn px(&self, value: i32) -> i32 {
        scale(value, self.dpi)
    }

    pub fn add(
        &self,
        class: PCWSTR,
        text: &str,
        style: u32,
        ex_style: u32,
        id: i32,
        rect: Rect,
    ) -> HWND {
        let text = wide(text);
        let control = unsafe {
            CreateWindowExW(
                ex_style,
                class,
                text.as_ptr(),
                WS_CHILD | WS_VISIBLE | style,
                self.px(rect.0),
                self.px(rect.1),
                self.px(rect.2),
                self.px(rect.3),
                self.window,
                id as isize as HMENU,
                GetModuleHandleW(null()),
                null(),
            )
        };
        unsafe { SendMessageW(control, WM_SETFONT, self.font.raw() as WPARAM, 1) };
        control
    }

    pub fn label(&self, id: i32, text: &str, rect: Rect) -> HWND {
        self.add(WC_STATIC, text, 0, 0, id, rect)
    }

    pub fn button(&self, id: i32, text: &str, rect: Rect, default: bool) -> HWND {
        let kind = if default {
            BS_DEFPUSHBUTTON
        } else {
            BS_PUSHBUTTON
        };
        self.add(WC_BUTTON, text, WS_TABSTOP | kind as u32, 0, id, rect)
    }

    pub fn checkbox(&self, id: i32, text: &str, rect: Rect, checked: bool) -> HWND {
        let control = self.add(
            WC_BUTTON,
            text,
            WS_TABSTOP | BS_AUTOCHECKBOX as u32,
            0,
            id,
            rect,
        );
        self.set_checked(id, checked);
        control
    }

    pub fn edit(&self, id: i32, text: &str, rect: Rect, style: u32) -> HWND {
        self.add(
            WC_EDIT,
            text,
            WS_TABSTOP | ES_AUTOHSCROLL as u32 | style,
            WS_EX_CLIENTEDGE,
            id,
            rect,
        )
    }

    /// `rect.3` is ignored; the drop-down list gets room for several items.
    pub fn combo(&self, id: i32, rect: Rect, items: &[String], selected: usize) -> HWND {
        let control = self.add(
            WC_COMBOBOXW,
            "",
            WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32,
            0,
            id,
            (rect.0, rect.1, rect.2, 200),
        );
        self.set_items(id, items, selected);
        control
    }

    pub fn set_items(&self, id: i32, items: &[String], selected: usize) {
        let combo = self.item(id);
        unsafe {
            SendMessageW(combo, CB_RESETCONTENT, 0, 0);
            for item in items {
                let text = wide(item);
                SendMessageW(combo, CB_ADDSTRING, 0, text.as_ptr() as LPARAM);
            }
            SendMessageW(combo, CB_SETCURSEL, selected, 0);
        }
    }

    /// A date picker whose check box means "has an expiry date".
    pub fn date(&self, id: i32, rect: Rect) -> HWND {
        self.add(
            DATETIMEPICK_CLASSW,
            "",
            WS_TABSTOP | DTS_SHOWNONE | DTS_SHORTDATEFORMAT,
            0,
            id,
            rect,
        )
    }

    pub fn item(&self, id: i32) -> HWND {
        unsafe { GetDlgItem(self.window, id) }
    }

    pub fn text(&self, id: i32) -> String {
        window_text(self.item(id))
    }

    pub fn set_text(&self, id: i32, text: &str) {
        let text = wide(text);
        unsafe { SetWindowTextW(self.item(id), text.as_ptr()) };
    }

    /// Reads a key from an edit control and zeroes the copy it read.
    pub fn secret(&self, id: i32) -> Option<Secret> {
        let control = self.item(id);
        let length = unsafe { GetWindowTextLengthW(control) }.max(0) as usize;
        let mut buffer = vec![0u16; length + 1];
        let copied = unsafe { GetWindowTextW(control, buffer.as_mut_ptr(), buffer.len() as i32) }
            .max(0) as usize;
        let raw = Secret::new(String::from_utf16_lossy(&buffer[..copied]));
        zero_wide(&mut buffer);
        Secret::from_input(raw?.expose())
    }

    pub fn clear(&self, id: i32) {
        self.set_text(id, "");
    }

    pub fn checked(&self, id: i32) -> bool {
        unsafe { SendMessageW(self.item(id), BM_GETCHECK, 0, 0) == BST_CHECKED as isize }
    }

    pub fn set_checked(&self, id: i32, checked: bool) {
        let state = if checked { BST_CHECKED } else { BST_UNCHECKED };
        unsafe { SendMessageW(self.item(id), BM_SETCHECK, state as WPARAM, 0) };
    }

    pub fn selected(&self, id: i32) -> Option<usize> {
        usize::try_from(unsafe { SendMessageW(self.item(id), CB_GETCURSEL, 0, 0) }).ok()
    }

    pub fn date_value(&self, id: i32) -> Option<Date> {
        let mut time = SYSTEMTIME::default();
        let result = unsafe {
            SendMessageW(
                self.item(id),
                DTM_GETSYSTEMTIME,
                0,
                (&raw mut time) as LPARAM,
            )
        };
        if result != GDT_VALID as isize {
            return None;
        }
        Date::new(
            i32::from(time.wYear),
            u32::from(time.wMonth),
            u32::from(time.wDay),
        )
    }

    pub fn set_date(&self, id: i32, date: Option<Date>) {
        let control = self.item(id);
        match date {
            Some(date) => {
                let time = SYSTEMTIME {
                    wYear: date.year() as u16,
                    wMonth: date.month() as u16,
                    wDay: date.day() as u16,
                    ..Default::default()
                };
                unsafe {
                    SendMessageW(
                        control,
                        DTM_SETSYSTEMTIME,
                        GDT_VALID as WPARAM,
                        (&raw const time) as LPARAM,
                    )
                };
            }
            None => unsafe {
                SendMessageW(control, DTM_SETSYSTEMTIME, GDT_NONE as WPARAM, 0);
            },
        }
    }

    pub fn enable(&self, id: i32, enabled: bool) {
        unsafe { EnableWindow(self.item(id), i32::from(enabled)) };
    }

    pub fn show(&self, id: i32, visible: bool) {
        unsafe { ShowWindow(self.item(id), if visible { SW_SHOW } else { SW_HIDE }) };
    }

    pub fn focus(&self, id: i32) {
        unsafe { SetFocus(self.item(id)) };
    }

    pub fn place(&self, id: i32, rect: Rect) {
        unsafe {
            MoveWindow(
                self.item(id),
                self.px(rect.0),
                self.px(rect.1),
                self.px(rect.2),
                self.px(rect.3),
                1,
            )
        };
    }

    pub fn refont(&self, id: i32) {
        unsafe { SendMessageW(self.item(id), WM_SETFONT, self.font.raw() as WPARAM, 1) };
    }
}

pub fn window_text(window: HWND) -> String {
    let length = unsafe { GetWindowTextLengthW(window) }.max(0) as usize;
    let mut buffer = vec![0u16; length + 1];
    let copied =
        unsafe { GetWindowTextW(window, buffer.as_mut_ptr(), buffer.len() as i32) }.max(0) as usize;
    String::from_utf16_lossy(&buffer[..copied])
}

/// A modal window. `create` builds controls; IDOK calls `accept`, IDCANCEL calls `cancel`.
pub trait Form {
    fn title(&self) -> String;
    /// Client size at 96 DPI.
    fn size(&self) -> (i32, i32);
    fn create(&mut self, ui: &Controls);
    /// Any other WM_COMMAND. `Some(true)` closes as accepted, `Some(false)` as cancelled.
    fn command(&mut self, _ui: &Controls, _id: i32, _code: u32) -> Option<bool> {
        None
    }
    /// Return `false` to keep the form open.
    fn accept(&mut self, _ui: &Controls) -> bool {
        true
    }
    fn cancel(&mut self, _ui: &Controls) {}
    /// Milliseconds after which the form closes as cancelled. `None` waits forever.
    fn timeout(&self) -> Option<u32> {
        None
    }
}

/// Timer that closes a form whose `timeout` elapsed.
const TIMEOUT_TIMER: usize = 1;

struct Host<'a> {
    form: RefCell<&'a mut dyn Form>,
    controls: OnceCell<Controls>,
    result: Cell<Option<bool>>,
}

impl Host<'_> {
    fn command(&self, id: i32, code: u32) {
        let Some(controls) = self.controls.get() else {
            return;
        };
        // Nested messages while a handler shows a dialog or waits on the network are dropped.
        let Ok(mut form) = self.form.try_borrow_mut() else {
            return;
        };
        let outcome = match id {
            IDOK => form.accept(controls).then_some(true),
            IDCANCEL => {
                form.cancel(controls);
                Some(false)
            }
            _ => form.command(controls, id, code),
        };
        if outcome.is_some() {
            self.result.set(outcome);
        }
    }

    /// Cancels a form that is going away without OK or Cancel, for example when a WM_QUIT
    /// ends its loop or its owner is destroyed, so `cancel` still clears what was typed.
    fn abandon(&self) {
        if self.result.get().is_some() {
            return;
        }
        if let (Some(controls), Ok(mut form)) = (self.controls.get(), self.form.try_borrow_mut()) {
            form.cancel(controls);
            self.result.set(Some(false));
        }
    }
}

/// Shows `form` modally over `owner` (which may be null) and returns whether it was accepted.
pub fn run_modal(owner: HWND, form: &mut dyn Form) -> bool {
    let class = wide(FORM_CLASS);
    if !register_class(&class, form_proc) {
        return false;
    }
    let title = wide(&form.title());
    let (width, height) = form.size();
    let host = Host {
        form: RefCell::new(form),
        controls: OnceCell::new(),
        result: Cell::new(None),
    };
    let style = WS_POPUP | WS_CAPTION | WS_SYSMENU;
    let ex_style = WS_EX_DLGMODALFRAME | WS_EX_CONTROLPARENT;
    let window = unsafe {
        CreateWindowExW(
            ex_style,
            class.as_ptr(),
            title.as_ptr(),
            style,
            0,
            0,
            0,
            0,
            owner,
            null_mut(),
            GetModuleHandleW(null()),
            (&raw const host).cast(),
        )
    };
    if window.is_null() {
        return false;
    }
    let controls = Controls::new(window);
    place(
        window,
        owner,
        (controls.px(width), controls.px(height)),
        style,
        ex_style,
        controls.dpi(),
    );
    let _ = host.controls.set(controls);
    if let (Some(controls), Ok(mut form)) = (host.controls.get(), host.form.try_borrow_mut()) {
        form.create(controls);
        if let Some(timeout) = form.timeout() {
            unsafe { SetTimer(window, TIMEOUT_TIMER, timeout, None) };
        }
    }
    unsafe {
        if !owner.is_null() {
            EnableWindow(owner, 0);
        }
        ShowWindow(window, SW_SHOW);
        SetForegroundWindow(window);
    }
    let mut message = MSG::default();
    while host.result.get().is_none() {
        let status = unsafe { GetMessageW(&mut message, null_mut(), 0, 0) };
        if status == -1 {
            break;
        }
        if status == 0 {
            unsafe { PostQuitMessage(message.wParam as i32) };
            break;
        }
        unsafe {
            if IsDialogMessageW(window, &message) == 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
    host.abandon();
    unsafe {
        if !owner.is_null() {
            EnableWindow(owner, 1);
            SetForegroundWindow(owner);
        }
        DestroyWindow(window);
    }
    host.result.get().unwrap_or(false)
}

/// Centers a window of the given client size over its owner, or over the work area.
fn place(window: HWND, owner: HWND, client: (i32, i32), style: u32, ex_style: u32, dpi: u32) {
    let mut frame = RECT {
        left: 0,
        top: 0,
        right: client.0,
        bottom: client.1,
    };
    unsafe { AdjustWindowRectExForDpi(&mut frame, style, 0, ex_style, dpi) };
    let (width, height) = (frame.right - frame.left, frame.bottom - frame.top);
    let mut area = RECT::default();
    let found = !owner.is_null() && unsafe { GetWindowRect(owner, &mut area) } != 0;
    if !found {
        unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut area).cast(), 0) };
    }
    let x = area.left + (area.right - area.left - width) / 2;
    let y = area.top + (area.bottom - area.top - height) / 2;
    unsafe {
        SetWindowPos(
            window,
            null_mut(),
            x,
            y,
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
    };
}

unsafe extern "system" fn form_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        let create = unsafe { &*(lparam as *const CREATESTRUCTW) };
        unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, create.lpCreateParams as isize) };
    }
    let pointer = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as *const Host<'static>;
    let Some(host) = (unsafe { pointer.as_ref() }) else {
        return unsafe { DefWindowProcW(window, message, wparam, lparam) };
    };
    match message {
        WM_COMMAND => {
            host.command((wparam & 0xffff) as i32, ((wparam >> 16) & 0xffff) as u32);
            0
        }
        WM_CLOSE => {
            host.command(IDCANCEL, BN_CLICKED);
            0
        }
        WM_TIMER if wparam == TIMEOUT_TIMER => {
            unsafe { KillTimer(window, TIMEOUT_TIMER) };
            host.command(IDCANCEL, BN_CLICKED);
            0
        }
        WM_DESTROY => {
            // The child controls still exist here, so `cancel` can clear them.
            host.abandon();
            0
        }
        WM_NCDESTROY => {
            unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, 0) };
            unsafe { DefWindowProcW(window, message, wparam, lparam) }
        }
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Recorder {
        cancelled: usize,
    }

    impl Form for Recorder {
        fn title(&self) -> String {
            String::new()
        }
        fn size(&self) -> (i32, i32) {
            (0, 0)
        }
        fn create(&mut self, _ui: &Controls) {}
        fn cancel(&mut self, _ui: &Controls) {
            self.cancelled += 1;
        }
    }

    fn host(form: &mut Recorder) -> Host<'_> {
        let host = Host {
            form: RefCell::new(form),
            controls: OnceCell::new(),
            result: Cell::new(None),
        };
        // No window: these tests only drive the host's bookkeeping.
        let _ = host.controls.set(Controls::new(null_mut()));
        host
    }

    #[test]
    fn a_form_torn_down_without_an_answer_is_cancelled_once() {
        let mut form = Recorder::default();
        {
            let host = host(&mut form);
            host.abandon();
            host.abandon();
            assert_eq!(host.result.get(), Some(false));
        }
        assert_eq!(form.cancelled, 1);
    }

    #[test]
    fn an_answered_form_is_not_cancelled_again() {
        let mut form = Recorder::default();
        {
            let host = host(&mut form);
            host.result.set(Some(true));
            host.abandon();
            assert_eq!(host.result.get(), Some(true));
        }
        assert_eq!(form.cancelled, 0);
    }
}
