//! Shows a registration command for the chosen key and client. It never contains the key.

use crate::gui::copy_text;
use crate::gui::form::{run_modal, Controls, Form};
use crate::keys::name::KeyName;
use crate::mcp_config::{codex_command, json_config};
use crate::text::t;
use std::path::Path;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BN_CLICKED, CBN_SELCHANGE, ES_AUTOVSCROLL, ES_MULTILINE, ES_READONLY, IDCANCEL, WS_VSCROLL,
};

const KEY_LABEL: i32 = 300;
const KEY: i32 = 301;
const CLIENT_LABEL: i32 = 302;
const CLIENT: i32 = 303;
const COMMAND_LABEL: i32 = 304;
const COMMAND: i32 = 305;
const MESSAGE: i32 = 306;
const COPY: i32 = 307;
const WIDTH: i32 = 560;
const JSON_CLIENT: usize = 1;

struct Connect<'a> {
    keys: &'a [KeyName],
    initial: Option<&'a KeyName>,
    launcher: &'a Path,
    in_temp: bool,
}

impl Connect<'_> {
    fn command_text(&self, ui: &Controls) -> String {
        let key = ui
            .selected(KEY)
            .and_then(|index| index.checked_sub(1))
            .and_then(|index| self.keys.get(index));
        if ui.selected(CLIENT) == Some(JSON_CLIENT) {
            serde_json::to_string_pretty(&json_config(self.launcher, key)).unwrap_or_default()
        } else {
            codex_command(self.launcher, key)
        }
    }

    fn refresh(&self, ui: &Controls) {
        ui.set_text(COMMAND, &self.command_text(ui).replace('\n', "\r\n"));
    }
}

impl Form for Connect<'_> {
    fn title(&self) -> String {
        t().connect_title.to_owned()
    }

    fn size(&self) -> (i32, i32) {
        (WIDTH, 310)
    }

    fn create(&mut self, ui: &Controls) {
        let text = t();
        let mut keys = vec![text.connect_default_key.to_owned()];
        keys.extend(self.keys.iter().map(ToString::to_string));
        let selected = self
            .initial
            .and_then(|name| self.keys.iter().position(|key| key == name))
            .map_or(0, |index| index + 1);
        ui.label(KEY_LABEL, text.connect_key_label, (16, 18, 100, 20));
        ui.combo(KEY, (124, 14, WIDTH - 140, 24), &keys, selected);
        ui.label(CLIENT_LABEL, text.connect_client_label, (16, 52, 100, 20));
        let clients = [text.client_codex.to_owned(), text.client_json.to_owned()];
        ui.combo(CLIENT, (124, 48, WIDTH - 140, 24), &clients, 0);
        ui.label(
            COMMAND_LABEL,
            text.connect_command_label,
            (16, 86, WIDTH - 32, 20),
        );
        ui.edit(
            COMMAND,
            "",
            (16, 108, WIDTH - 32, 110),
            (ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32 | WS_VSCROLL,
        );
        ui.label(
            MESSAGE,
            if self.in_temp { text.banner_temp } else { "" },
            (16, 226, WIDTH - 32, 36),
        );
        ui.button(
            COPY,
            text.button_copy,
            (WIDTH - 16 - 208, 268, 100, 28),
            !self.in_temp,
        );
        ui.button(
            IDCANCEL,
            text.button_close,
            (WIDTH - 16 - 100, 268, 100, 28),
            self.in_temp,
        );
        ui.enable(COPY, !self.in_temp);
        self.refresh(ui);
        ui.focus(KEY);
    }

    fn command(&mut self, ui: &Controls, id: i32, code: u32) -> Option<bool> {
        if (id == KEY || id == CLIENT) && code == CBN_SELCHANGE {
            self.refresh(ui);
        }
        if id == COPY
            && code == BN_CLICKED
            && !self.in_temp
            && copy_text(ui.window, &self.command_text(ui))
        {
            ui.set_text(MESSAGE, t().copied);
        }
        None
    }
}

pub fn show(
    owner: HWND,
    keys: &[KeyName],
    initial: Option<&KeyName>,
    launcher: &Path,
    in_temp: bool,
) {
    let mut form = Connect {
        keys,
        initial,
        launcher,
        in_temp,
    };
    run_modal(owner, &mut form);
}
