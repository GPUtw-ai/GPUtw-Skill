//! "GPUtw MCP 管理": one window per test group, with the Keys tab.

use crate::clock::{filetime_to_unix, format_local, Clock, SystemClock};
use crate::connections::{self, Connection};
use crate::gui::connect_dialog;
use crate::gui::dialogs;
use crate::gui::form::{Controls, Rect};
use crate::gui::key_dialog::{self, KeyDialogMode, KeyDialogResult};
use crate::gui::skill_tab::{self, SkillTab};
use crate::gui::{self, list, Services};
use crate::instance;
use crate::keys::legacy::{LegacyEnv, UserEnvironment};
use crate::keys::manager::{KeyEntry, DAILY_PROBE_AGE};
use crate::keys::name::KeyName;
use crate::keys::probe::{GpuTwProber, Probe, Prober};
use crate::keys::secret::Secret;
use crate::keys::vault;
use crate::lang::{self, ContentLang};
use crate::launch;
use crate::mcp_config;
use crate::platform::present::STATUS_SITE;
use crate::text::{fill, t};
use crate::win::{message_box, shared, wide, window_is_ours, Handle};
use std::cell::{Cell, RefCell};
use std::env;
use std::io;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::thread;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::{
    GetSysColorBrush, SetBkMode, SetTextColor, COLOR_BTNFACE, HDC, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Controls::{
    LVN_ITEMCHANGED, LVS_NOSORTHEADER, LVS_REPORT, LVS_SHOWSELALWAYS, LVS_SINGLESEL, NMHDR,
    NM_CLICK, NM_RETURN, WC_LINK, WC_LISTVIEWW, WC_TABCONTROLW,
};
use windows_sys::Win32::UI::Controls::{TCM_GETCURSEL, TCN_SELCHANGE};
use windows_sys::Win32::UI::HiDpi::AdjustWindowRectExForDpi;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// GPUtw's documentation for AI assistants, which explains how to create a key, in the
/// language the status page uses.
pub fn key_help_url(lang: ContentLang) -> String {
    format!("{STATUS_SITE}{}", lang.key_help_path())
}
const CLASS: &str = "GPUtwMcpManager";

const TAB: i32 = 10;
const INTRO: i32 = 11;
const HELP_LINK: i32 = 12;
const TEMP_BANNER: i32 = 13;
const LEGACY_BANNER: i32 = 14;
pub(crate) const IMPORT: i32 = 15;
const ONBOARDING: i32 = 16;
const KEY_LIST: i32 = 17;
pub(crate) const ADD: i32 = 20;
pub(crate) const ROTATE: i32 = 21;
pub(crate) const RENAME: i32 = 22;
pub(crate) const SET_DEFAULT: i32 = 23;
pub(crate) const REMOVE: i32 = 24;
pub(crate) const CHECK: i32 = 25;
pub(crate) const CONNECT: i32 = 26;
const CONNECTIONS_LABEL: i32 = 30;
const CONNECTION_LIST: i32 = 31;
const ACTIONS: [i32; 7] = [ADD, ROTATE, RENAME, SET_DEFAULT, REMOVE, CHECK, CONNECT];
const ALL_CONTROLS: [i32; 17] = [
    TAB,
    INTRO,
    HELP_LINK,
    TEMP_BANNER,
    LEGACY_BANNER,
    IMPORT,
    ONBOARDING,
    KEY_LIST,
    ADD,
    ROTATE,
    RENAME,
    SET_DEFAULT,
    REMOVE,
    CHECK,
    CONNECT,
    CONNECTIONS_LABEL,
    CONNECTION_LIST,
];
const IN_USE_COLUMN: i32 = 5;
/// Column widths at 96 DPI, shared by `build` and `rescale`.
const KEY_COLUMNS: [i32; 6] = [130, 60, 100, 150, 90, 70];
const CONNECTION_COLUMNS: [i32; 4] = [200, 140, 170, 150];
const REFRESH_TIMER: usize = 1;
const REFRESH_MS: u32 = 2_000;
const CHECKED: u32 = WM_APP + 10;
const WIDTH: i32 = 720;
const HIDDEN: Rect = (0, 0, 0, 0);
/// COLORREF is 0x00BBGGRR.
const BANNER_RED: u32 = 0x0000_00C0;

pub fn run() -> u8 {
    gui::init();
    let suffix = match instance::suffix() {
        Ok(suffix) => suffix,
        Err(error) => return fail(&error.to_string()),
    };
    let class_name = format!("{CLASS}{suffix}");
    let _single = match single_instance(&suffix) {
        Ok(Some(handle)) => handle,
        Ok(None) => {
            activate(&class_name);
            return 0;
        }
        Err(error) => return fail(&error.to_string()),
    };
    let services = match Services::open() {
        Ok(services) => services,
        Err(error) => return fail(&error_text(&error)),
    };
    let class = wide(&class_name);
    if !gui::register_class(&class, manager_proc) {
        return fail(&io::Error::last_os_error().to_string());
    }
    let shell = Shell {
        pending: RefCell::new(Some(services)),
        state: RefCell::new(None),
        missed_check: Cell::new(false),
    };
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    let title = wide(t().manager_title);
    let window = unsafe {
        CreateWindowExW(
            WS_EX_CONTROLPARENT,
            class.as_ptr(),
            title.as_ptr(),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            800,
            600,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            (&raw const shell).cast(),
        )
    };
    if window.is_null() {
        return fail(&io::Error::last_os_error().to_string());
    }
    unsafe {
        ShowWindow(window, SW_SHOWNORMAL);
        SetForegroundWindow(window);
    }
    let mut message = MSG::default();
    unsafe {
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            if IsDialogMessageW(window, &message) == 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
    0
}

fn fail(message: &str) -> u8 {
    message_box(null_mut(), t().manager_title, message, MB_ICONERROR);
    1
}

fn error_text(error: &io::Error) -> String {
    if vault::is_unavailable(error) {
        t().vault_unavailable.to_owned()
    } else {
        error.to_string()
    }
}

/// `None` when another manager window of this group is already open.
fn single_instance(suffix: &str) -> io::Result<Option<Handle>> {
    let name = wide(&format!("Local\\GPUtwMcp.Manager{suffix}"));
    let raw = unsafe { CreateMutexW(null(), 0, name.as_ptr()) };
    let existed = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    let handle = shared(Handle::new(raw)?)?;
    Ok((!existed).then_some(handle))
}

fn activate(class_name: &str) {
    let class = wide(class_name);
    unsafe {
        let window = FindWindowW(class.as_ptr(), null());
        if window.is_null() || !window_is_ours(window) {
            return;
        }
        if IsIconic(window) != 0 {
            ShowWindow(window, SW_RESTORE);
        }
        SetForegroundWindow(window);
    }
}

fn start_daily_check(window: HWND) {
    let target = window as usize;
    let _ = thread::Builder::new()
        .name("GPUtw key check".into())
        .spawn(move || {
            if let Ok(services) = Services::open() {
                let _ = services.manager().check_all(Some(DAILY_PROBE_AGE));
            }
            unsafe { PostMessageW(target as HWND, CHECKED, 0, 0) };
        });
}

fn banner_color(wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
    if unsafe { GetDlgCtrlID(lparam as HWND) } != TEMP_BANNER {
        return None;
    }
    let context = wparam as HDC;
    unsafe {
        SetTextColor(context, BANNER_RED);
        SetBkMode(context, TRANSPARENT as i32);
        Some(GetSysColorBrush(COLOR_BTNFACE) as LRESULT)
    }
}

struct Shell {
    pending: RefCell<Option<Services>>,
    state: RefCell<Option<Manager>>,
    /// A daily check finished while a dialog held the state; reload on the next refresh.
    missed_check: Cell<bool>,
}

/// What `route` needs to know about a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Routed {
    /// A daily check finished.
    Check,
    /// The periodic refresh of the connections.
    Refresh,
    Other,
}

impl Routed {
    fn of(message: u32, wparam: WPARAM) -> Self {
        match message {
            CHECKED => Self::Check,
            WM_TIMER if wparam == REFRESH_TIMER => Self::Refresh,
            _ => Self::Other,
        }
    }
}

/// Runs `handle` on the manager unless a handler that shows a dialog still holds it; then
/// the message falls through to the default procedure. A finished daily check that arrives
/// meanwhile is remembered, and `catch_up` runs on the next periodic refresh, so painting or
/// activation right after a dialog closes does not reload the lists.
fn route<T, R>(
    state: &RefCell<Option<T>>,
    missed_check: &Cell<bool>,
    routed: Routed,
    handle: impl FnOnce(&mut T) -> Option<R>,
    catch_up: impl FnOnce(&mut T),
) -> Option<R> {
    let Ok(mut state) = state.try_borrow_mut() else {
        if routed == Routed::Check {
            missed_check.set(true);
        }
        return None;
    };
    let manager = state.as_mut()?;
    let result = handle(manager);
    match routed {
        // A daily check that gets through reloads by itself.
        Routed::Check => missed_check.set(false),
        Routed::Refresh if missed_check.take() => catch_up(manager),
        _ => {}
    }
    result
}

pub(crate) struct Manager {
    pub(crate) services: Services,
    pub(crate) ui: Controls,
    pub(crate) keys: Vec<KeyEntry>,
    connections: Vec<Connection>,
    legacy: bool,
    pub(crate) in_temp: bool,
    pub(crate) launcher: PathBuf,
    tab: usize,
    skill: SkillTab,
}

impl Manager {
    fn create(window: HWND, services: Services) -> Self {
        let launcher = env::current_exe().unwrap_or_default();
        let mut manager = Self {
            services,
            ui: Controls::new(window),
            keys: Vec::new(),
            connections: Vec::new(),
            legacy: false,
            in_temp: mcp_config::in_temporary_folder(&launcher),
            launcher,
            tab: 0,
            skill: SkillTab::new(),
        };
        manager.build();
        manager.reload(None);
        unsafe { SetTimer(window, REFRESH_TIMER, REFRESH_MS, None) };
        start_daily_check(window);
        manager
    }

    fn build(&self) {
        let ui = &self.ui;
        let text = t();
        let tab = ui.add(WC_TABCONTROLW, "", WS_CLIPSIBLINGS, 0, TAB, HIDDEN);
        list::add_tab(tab, 0, text.tab_keys);
        list::add_tab(tab, 1, text.tab_skill);
        ui.label(INTRO, text.keys_intro, HIDDEN);
        ui.add(
            WC_LINK,
            text.keys_help_link,
            WS_TABSTOP,
            0,
            HELP_LINK,
            HIDDEN,
        );
        ui.label(TEMP_BANNER, text.banner_temp, HIDDEN);
        ui.label(LEGACY_BANNER, text.banner_legacy, HIDDEN);
        ui.button(IMPORT, text.button_import, HIDDEN, false);
        ui.label(ONBOARDING, text.onboarding, HIDDEN);
        let keys = ui.add(
            WC_LISTVIEWW,
            "",
            WS_TABSTOP | LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | LVS_NOSORTHEADER,
            WS_EX_CLIENTEDGE,
            KEY_LIST,
            HIDDEN,
        );
        list::add_columns(
            keys,
            ui,
            &[
                text.column_name,
                text.column_default,
                text.column_expiry,
                text.column_status,
                text.column_tail,
                text.column_in_use,
            ],
            &KEY_COLUMNS,
        );
        let labels = [
            text.button_add,
            text.button_rotate,
            text.button_rename,
            text.button_set_default,
            text.button_remove,
            text.button_check,
            text.button_connect,
        ];
        for (id, label) in ACTIONS.into_iter().zip(labels) {
            ui.button(id, label, HIDDEN, false);
        }
        ui.label(CONNECTIONS_LABEL, text.connections_label, HIDDEN);
        let connections = ui.add(
            WC_LISTVIEWW,
            "",
            WS_TABSTOP | LVS_REPORT | LVS_NOSORTHEADER,
            WS_EX_CLIENTEDGE,
            CONNECTION_LIST,
            HIDDEN,
        );
        list::add_columns(
            connections,
            ui,
            &[
                text.column_client,
                text.column_key,
                text.column_source,
                text.column_started,
            ],
            &CONNECTION_COLUMNS,
        );
        self.skill.build(ui);
    }

    /// Places every control from the top down, skipping hidden banners.
    fn layout(&self) {
        let ui = &self.ui;
        ui.place(TAB, (12, 8, WIDTH - 24, 28));
        let keys = self.tab == 0;
        for id in &ALL_CONTROLS[1..] {
            ui.show(*id, keys);
        }
        self.skill.show(ui, !keys);
        if !keys {
            let bottom = self.skill.layout(ui, 44);
            self.resize_client(bottom);
            return;
        }
        let inner = WIDTH - 32;
        let mut y = 44;
        ui.place(INTRO, (16, y, inner, 36));
        y += 38;
        ui.place(HELP_LINK, (16, y, inner, 18));
        y += 26;
        ui.show(TEMP_BANNER, self.in_temp);
        if self.in_temp {
            ui.place(TEMP_BANNER, (16, y, inner, 36));
            y += 42;
        }
        ui.show(LEGACY_BANNER, self.legacy);
        ui.show(IMPORT, self.legacy);
        if self.legacy {
            ui.place(LEGACY_BANNER, (16, y, inner - 166, 36));
            ui.place(IMPORT, (WIDTH - 16 - 156, y + 4, 156, 28));
            y += 42;
        }
        let empty = self.keys.is_empty();
        ui.show(ONBOARDING, empty);
        if empty {
            ui.place(ONBOARDING, (16, y, inner, 72));
            y += 78;
        }
        ui.place(KEY_LIST, (16, y, inner, 150));
        y += 158;
        for (index, id) in ACTIONS.into_iter().enumerate() {
            ui.place(id, (16 + index as i32 * 98, y, 93, 28));
        }
        y += 38;
        ui.place(CONNECTIONS_LABEL, (16, y, inner, 18));
        y += 22;
        ui.place(CONNECTION_LIST, (16, y, inner, 120));
        y += 132;
        self.resize_client(y);
    }

    fn resize_client(&self, height: i32) {
        let window = self.ui.window;
        let style = unsafe { GetWindowLongW(window, GWL_STYLE) } as u32;
        let ex_style = unsafe { GetWindowLongW(window, GWL_EXSTYLE) } as u32;
        let mut frame = RECT {
            left: 0,
            top: 0,
            right: self.ui.px(WIDTH),
            bottom: self.ui.px(height),
        };
        unsafe {
            AdjustWindowRectExForDpi(&mut frame, style, 0, ex_style, self.ui.dpi());
            SetWindowPos(
                window,
                null_mut(),
                0,
                0,
                frame.right - frame.left,
                frame.bottom - frame.top,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    fn handle(&mut self, message: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
        match message {
            WM_COMMAND => {
                if ((wparam >> 16) & 0xffff) as u32 == BN_CLICKED {
                    self.command((wparam & 0xffff) as i32);
                }
                Some(0)
            }
            WM_NOTIFY => {
                let header = unsafe { &*(lparam as *const NMHDR) };
                self.notify(header);
                Some(0)
            }
            WM_TIMER if wparam == REFRESH_TIMER => {
                self.refresh_connections();
                Some(0)
            }
            CHECKED => {
                self.reload(None);
                Some(0)
            }
            WM_DPICHANGED => {
                let suggested = unsafe { *(lparam as *const RECT) };
                self.rescale((wparam & 0xffff) as u32, suggested);
                Some(0)
            }
            _ => None,
        }
    }

    fn command(&mut self, id: i32) {
        match id {
            ADD => self.add_key(),
            ROTATE => self.rotate_key(),
            RENAME => self.rename_key(),
            SET_DEFAULT => self.set_default(),
            REMOVE => self.remove_key(),
            CHECK => self.check(),
            CONNECT => self.connect(),
            IMPORT => self.import_legacy(),
            id if SkillTab::owns(id) => {
                self.skill.command(&self.ui, &self.services.dir, id);
            }
            _ => {}
        }
    }

    fn notify(&mut self, header: &NMHDR) {
        let id = header.idFrom as i32;
        if id == HELP_LINK && matches!(header.code, NM_CLICK | NM_RETURN) {
            launch::open_url(&key_help_url(lang::content_lang()));
        }
        if id == KEY_LIST && header.code == LVN_ITEMCHANGED {
            self.update_buttons();
        }
        if id == skill_tab::LIST && header.code == LVN_ITEMCHANGED {
            self.skill.update_buttons(&self.ui);
        }
        if id == TAB && header.code == TCN_SELCHANGE {
            let index = unsafe { SendMessageW(self.ui.item(TAB), TCM_GETCURSEL, 0, 0) };
            self.tab = usize::try_from(index).unwrap_or(0);
            if self.tab == 1 {
                self.skill.reload(&self.ui, &self.services.dir);
            }
            self.layout();
        }
    }

    fn rescale(&mut self, dpi: u32, suggested: RECT) {
        self.ui.set_dpi(dpi);
        for id in ALL_CONTROLS {
            self.ui.refont(id);
        }
        for id in skill_tab::CONTROLS {
            self.ui.refont(id);
        }
        list::set_column_widths(self.ui.item(KEY_LIST), &self.ui, &KEY_COLUMNS);
        list::set_column_widths(self.ui.item(CONNECTION_LIST), &self.ui, &CONNECTION_COLUMNS);
        list::set_column_widths(self.ui.item(skill_tab::LIST), &self.ui, &skill_tab::COLUMNS);
        unsafe {
            SetWindowPos(
                self.ui.window,
                null_mut(),
                suggested.left,
                suggested.top,
                suggested.right - suggested.left,
                suggested.bottom - suggested.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )
        };
        self.layout();
    }

    pub(crate) fn info(&self, message: &str) {
        message_box(
            self.ui.window,
            t().manager_title,
            message,
            MB_ICONINFORMATION,
        );
    }

    pub(crate) fn error(&self, message: &str) {
        message_box(self.ui.window, t().manager_title, message, MB_ICONWARNING);
    }

    pub(crate) fn selected_key(&self) -> Option<KeyName> {
        list::selected(self.ui.item(KEY_LIST))
            .and_then(|row| self.keys.get(row))
            .map(|entry| entry.name.clone())
    }

    /// Reloads keys, banners and connections, then selects `select` or the previous row.
    pub(crate) fn reload(&mut self, select: Option<&KeyName>) {
        let selected = select.cloned().or_else(|| self.selected_key());
        match self.services.manager().list() {
            Ok(keys) => self.keys = keys,
            Err(error) => {
                self.keys.clear();
                self.error(&error_text(&error));
            }
        }
        self.legacy = UserEnvironment.read().is_some();
        self.connections = connections::list().unwrap_or_default();
        self.fill_keys();
        if let Some(row) =
            selected.and_then(|name| self.keys.iter().position(|entry| entry.name == name))
        {
            list::select(self.ui.item(KEY_LIST), row);
        }
        self.fill_connections();
        self.layout();
        self.update_buttons();
    }

    fn fill_keys(&self) {
        let text = t();
        let rows: Vec<Vec<String>> = self
            .keys
            .iter()
            .map(|entry| {
                vec![
                    entry.name.to_string(),
                    if entry.is_default {
                        "✓".to_owned()
                    } else {
                        String::new()
                    },
                    entry
                        .expires
                        .map_or_else(|| text.never_expires.to_owned(), |date| date.to_string()),
                    entry.state.label(text),
                    format!("…{}", entry.tail),
                    connections::count_for(&self.connections, &entry.name).to_string(),
                ]
            })
            .collect();
        list::set_rows(self.ui.item(KEY_LIST), &rows);
    }

    fn fill_connections(&self) {
        let text = t();
        let offset = SystemClock.utc_offset();
        let rows: Vec<Vec<String>> = self
            .connections
            .iter()
            .map(|connection| {
                vec![
                    if connection.client.is_empty() {
                        text.unknown_client_name.to_owned()
                    } else {
                        connection.client.clone()
                    },
                    connection
                        .key
                        .as_ref()
                        .map(ToString::to_string)
                        .unwrap_or_default(),
                    connection.source.label(text).to_owned(),
                    format_local(filetime_to_unix(connection.created), offset),
                ]
            })
            .collect();
        list::set_rows(self.ui.item(CONNECTION_LIST), &rows);
    }

    fn refresh_connections(&mut self) {
        let connections = connections::list().unwrap_or_default();
        if connections == self.connections {
            return;
        }
        self.connections = connections;
        self.fill_connections();
        let keys = self.ui.item(KEY_LIST);
        for (row, entry) in self.keys.iter().enumerate() {
            let count = connections::count_for(&self.connections, &entry.name);
            list::set_cell(keys, row, IN_USE_COLUMN, &count.to_string());
        }
    }

    fn update_buttons(&self) {
        let selected = self.selected_key().is_some();
        for id in [ROTATE, RENAME, SET_DEFAULT, REMOVE, CHECK] {
            self.ui.enable(id, selected);
        }
    }

    fn set_default(&mut self) {
        let Some(name) = self.selected_key() else {
            return;
        };
        if let Err(error) = self.services.manager().set_default(Some(&name)) {
            self.error(&error.to_string());
        }
        self.reload(Some(&name));
    }

    fn check(&mut self) {
        let Some(name) = self.selected_key() else {
            return;
        };
        let text = t();
        let manager = self.services.manager();
        let secret = match manager.read_secret(&name) {
            Ok(secret) => secret,
            Err(error) => {
                self.error(&error.to_string());
                return;
            }
        };
        let probe = gui::busy(self.ui.window, || GpuTwProber.probe(&secret));
        let recorded = manager.record_probe(&name, &secret, probe);
        drop(secret);
        let status = match recorded {
            Ok(_) if probe == Probe::Unreachable => text.probe_unreachable.to_owned(),
            Ok(state) => state.label(text),
            Err(error) => error.to_string(),
        };
        self.info(&fill(
            text.check_done,
            &[("name", name.as_str()), ("status", &status)],
        ));
        self.reload(Some(&name));
    }

    fn names(&self) -> Vec<KeyName> {
        self.keys.iter().map(|entry| entry.name.clone()).collect()
    }

    fn add_key(&mut self) {
        let has_default = self.keys.iter().any(|entry| entry.is_default);
        let mode = KeyDialogMode::Add {
            existing: self.names(),
        };
        if let Some(result) = key_dialog::show(self.ui.window, mode, !has_default) {
            self.save_from_dialog(result, false);
        }
    }

    fn rotate_key(&mut self) {
        let Some(entry) = self
            .selected_key()
            .and_then(|name| self.keys.iter().find(|entry| entry.name == name))
        else {
            return;
        };
        let mode = KeyDialogMode::Rotate(entry.name.clone());
        let is_default = entry.is_default;
        if let Some(result) = key_dialog::show(self.ui.window, mode, is_default) {
            self.save_from_dialog(result, true);
        }
    }

    fn save_from_dialog(&mut self, result: KeyDialogResult, replace: bool) {
        let KeyDialogResult {
            key,
            probe,
            clear_clipboard,
        } = result;
        let name = key.name.clone();
        match self.services.manager().save_key(key, probe, replace) {
            Ok(()) => {
                if clear_clipboard {
                    gui::clear_clipboard(self.ui.window);
                }
                if probe.is_none() {
                    self.info(t().saved_unchecked);
                }
            }
            Err(error) => self.error(&error.to_string()),
        }
        self.reload(Some(&name));
    }

    fn rename_key(&mut self) {
        let Some(old) = self.selected_key() else {
            return;
        };
        let text = t();
        let label = fill(text.rename_label, &[("name", old.as_str())]);
        let Some(answer) =
            dialogs::prompt_text(self.ui.window, text.rename_title, &label, old.as_str())
        else {
            return;
        };
        let Some(new) = KeyName::parse(&answer) else {
            self.error(text.invalid_key_name);
            return;
        };
        if new == old {
            return;
        }
        match self.services.manager().rename(&old, &new) {
            Ok(_) => self.info(&fill(
                text.renamed_notice,
                &[("old", old.as_str()), ("new", new.as_str())],
            )),
            Err(error) => self.error(&error.to_string()),
        }
        self.reload(Some(&new));
    }

    fn remove_key(&mut self) {
        let Some(name) = self.selected_key() else {
            return;
        };
        let text = t();
        let question = fill(text.remove_question, &[("name", name.as_str())]);
        let buttons = [text.button_cancel, text.button_remove_confirm];
        if dialogs::ask(self.ui.window, text.remove_title, &question, &buttons, 0) != Some(1) {
            return;
        }
        let manager = self.services.manager();
        let was_default = match manager.remove(&name) {
            Ok(was_default) => was_default,
            Err(error) => {
                self.error(&error.to_string());
                self.reload(None);
                return;
            }
        };
        let others: Vec<KeyName> = self
            .names()
            .into_iter()
            .filter(|other| *other != name)
            .collect();
        if was_default && !others.is_empty() {
            let mut items = vec![text.no_default_choice.to_owned()];
            items.extend(others.iter().map(ToString::to_string));
            let choice = dialogs::choose(
                self.ui.window,
                text.choose_default_title,
                text.choose_default_label,
                &items,
                0,
            );
            if let Some(next) = choice
                .and_then(|index| index.checked_sub(1))
                .and_then(|index| others.get(index))
            {
                if let Err(error) = manager.set_default(Some(next)) {
                    self.error(&error.to_string());
                }
            }
        }
        self.reload(None);
    }

    fn connect(&mut self) {
        let names = self.names();
        let initial = self.selected_key();
        connect_dialog::show(
            self.ui.window,
            &names,
            initial.as_ref(),
            &self.launcher,
            self.in_temp,
        );
    }

    fn import_legacy(&mut self) {
        let text = t();
        let Some(legacy) = UserEnvironment.read() else {
            self.reload(None);
            return;
        };
        // The variable was typed by hand; clean and validate it like any other entry path
        // before it reaches the Authorization header or Credential Manager.
        let Some(secret) = Secret::from_input(legacy.expose()) else {
            self.error(text.key_input_invalid);
            return;
        };
        drop(legacy);
        let Some(answer) = dialogs::prompt_text(
            self.ui.window,
            text.import_title,
            text.import_name_label,
            "imported",
        ) else {
            return;
        };
        let Some(name) = KeyName::parse(&answer) else {
            self.error(text.invalid_key_name);
            return;
        };
        let probe = gui::busy(self.ui.window, || GpuTwProber.probe(&secret));
        let buttons = [text.button_back, text.button_save_anyway];
        if probe == Probe::Rejected
            && dialogs::ask(
                self.ui.window,
                text.rejected_title,
                text.rejected_question,
                &buttons,
                0,
            ) != Some(1)
        {
            return;
        }
        let recorded = (probe != Probe::Unreachable).then_some(probe);
        let imported = self
            .services
            .manager()
            .import(secret, name.clone(), recorded);
        if let Err(error) = imported {
            self.error(&error.to_string());
            self.reload(None);
            return;
        }
        let question = fill(text.import_delete_question, &[("name", name.as_str())]);
        let choices = [text.button_keep, text.button_delete];
        if dialogs::ask(self.ui.window, text.import_title, &question, &choices, 0) == Some(1) {
            if let Err(error) = UserEnvironment.remove() {
                self.error(&error.to_string());
            }
        }
        self.reload(Some(&name));
    }
}

unsafe extern "system" fn manager_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        let create = unsafe { &*(lparam as *const CREATESTRUCTW) };
        unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, create.lpCreateParams as isize) };
    }
    let pointer = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as *const Shell;
    let Some(shell) = (unsafe { pointer.as_ref() }) else {
        return unsafe { DefWindowProcW(window, message, wparam, lparam) };
    };
    match message {
        WM_CREATE => {
            let services = shell.pending.borrow_mut().take();
            if let Some(services) = services {
                let manager = Manager::create(window, services);
                *shell.state.borrow_mut() = Some(manager);
            }
            0
        }
        WM_CTLCOLORSTATIC => banner_color(wparam, lparam)
            .unwrap_or_else(|| unsafe { DefWindowProcW(window, message, wparam, lparam) }),
        WM_CLOSE => {
            // While a dialog or slow work holds the state, destroying the window would pull
            // it out from under the running handler.
            let in_use =
                unsafe { IsWindowEnabled(window) } == 0 || shell.state.try_borrow_mut().is_err();
            if !in_use {
                unsafe { DestroyWindow(window) };
            }
            0
        }
        WM_DESTROY => {
            unsafe {
                KillTimer(window, REFRESH_TIMER);
                PostQuitMessage(0);
            }
            0
        }
        WM_NCDESTROY => {
            unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, 0) };
            unsafe { DefWindowProcW(window, message, wparam, lparam) }
        }
        _ => {
            // A handler that shows a dialog keeps the state borrowed; nested messages fall
            // through to the default procedure.
            let handled = route(
                &shell.state,
                &shell.missed_check,
                Routed::of(message, wparam),
                |manager| manager.handle(message, wparam, lparam),
                |manager| manager.reload(None),
            );
            handled.unwrap_or_else(|| unsafe { DefWindowProcW(window, message, wparam, lparam) })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_daily_check_that_arrives_during_a_dialog_is_applied_on_the_next_refresh() {
        let state = RefCell::new(Some(Vec::new()));
        let missed = Cell::new(false);
        {
            let _dialog = state.borrow_mut();
            let timer = route(
                &state,
                &missed,
                Routed::Refresh,
                |_: &mut Vec<&str>| Some(1),
                |_| {},
            );
            assert_eq!(timer, None);
            assert!(!missed.get());
            let checked = route(
                &state,
                &missed,
                Routed::Check,
                |_: &mut Vec<&str>| Some(2),
                |_| {},
            );
            assert_eq!(checked, None);
            assert!(missed.get());
        }
        // Painting or activation right after the dialog closes does not reload.
        let paint = route(
            &state,
            &missed,
            Routed::Other,
            |log| {
                log.push("paint");
                Some(3)
            },
            |log| log.push("reload"),
        );
        assert_eq!(paint, Some(3));
        assert!(missed.get());
        let next = route(
            &state,
            &missed,
            Routed::Refresh,
            |log| {
                log.push("timer");
                Some(4)
            },
            |log| log.push("reload"),
        );
        assert_eq!(next, Some(4));
        assert!(!missed.get());
        assert_eq!(*state.borrow(), Some(vec!["paint", "timer", "reload"]));
        // Nothing is left to catch up on.
        route(
            &state,
            &missed,
            Routed::Refresh,
            |_| Some(5),
            |log| log.push("again"),
        );
        assert_eq!(*state.borrow(), Some(vec!["paint", "timer", "reload"]));
    }

    #[test]
    fn a_missed_check_is_not_reloaded_twice_when_the_next_one_arrives() {
        let state = RefCell::new(Some(Vec::new()));
        let missed = Cell::new(true);
        route(
            &state,
            &missed,
            Routed::Check,
            |log| {
                log.push("checked");
                Some(0)
            },
            |log| log.push("reload"),
        );
        assert!(!missed.get());
        route(
            &state,
            &missed,
            Routed::Refresh,
            |_| Some(1),
            |log| log.push("reload"),
        );
        assert_eq!(*state.borrow(), Some(vec!["checked"]));
    }

    #[test]
    fn messages_are_sorted_for_routing() {
        assert_eq!(Routed::of(CHECKED, 0), Routed::Check);
        assert_eq!(Routed::of(WM_TIMER, REFRESH_TIMER), Routed::Refresh);
        assert_eq!(Routed::of(WM_TIMER, REFRESH_TIMER + 1), Routed::Other);
        assert_eq!(Routed::of(WM_PAINT, REFRESH_TIMER), Routed::Other);
    }

    #[test]
    fn the_key_help_link_follows_the_status_page_language() {
        assert_eq!(
            key_help_url(ContentLang::Chinese),
            "https://gputw.ai/zh-TW/docs/ai-assistant"
        );
        assert_eq!(
            key_help_url(ContentLang::Japanese),
            "https://gputw.ai/ja/docs/ai-assistant"
        );
        assert_eq!(
            key_help_url(ContentLang::English),
            "https://gputw.ai/en/docs/ai-assistant"
        );
    }
}
