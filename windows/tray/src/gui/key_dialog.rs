//! Add or replace a key. The key field is masked and never shown back.

use crate::gui::busy;
use crate::gui::dialogs::{ask, ok_cancel, summary_text};
use crate::gui::form::{run_modal, Controls, Form};
use crate::keys::manager::NewKey;
use crate::keys::name::KeyName;
use crate::keys::probe::{GpuTwProber, Probe, Prober};
use crate::text::{fill, t};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EN_CHANGE, ES_LOWERCASE, ES_PASSWORD, ES_READONLY,
};

const NAME_LABEL: i32 = 200;
const NAME: i32 = 201;
const SECRET_LABEL: i32 = 202;
const SECRET: i32 = 203;
const SUMMARY: i32 = 204;
const EXPIRY_LABEL: i32 = 205;
const EXPIRY: i32 = 206;
const EXPIRY_HINT: i32 = 207;
const MAKE_DEFAULT: i32 = 208;
const CLEAR_CLIPBOARD: i32 = 209;
const MESSAGE: i32 = 210;
const WIDTH: i32 = 460;

pub enum KeyDialogMode {
    Add { existing: Vec<KeyName> },
    Rotate(KeyName),
}

pub struct KeyDialogResult {
    pub key: NewKey,
    /// `None` when GPUtw could not be reached; the key is saved as not checked.
    pub probe: Option<Probe>,
    pub clear_clipboard: bool,
}

struct KeyDialog {
    mode: KeyDialogMode,
    make_default: bool,
    result: Option<KeyDialogResult>,
}

impl KeyDialog {
    fn refuse(&self, ui: &Controls, focus: i32, message: &str) -> bool {
        ui.set_text(MESSAGE, message);
        ui.focus(focus);
        false
    }
}

impl Form for KeyDialog {
    fn title(&self) -> String {
        match &self.mode {
            KeyDialogMode::Add { .. } => t().add_title.to_owned(),
            KeyDialogMode::Rotate(name) => fill(t().rotate_title, &[("name", name.as_str())]),
        }
    }

    fn size(&self) -> (i32, i32) {
        (WIDTH, 300)
    }

    fn create(&mut self, ui: &Controls) {
        let text = t();
        let (name, read_only) = match &self.mode {
            KeyDialogMode::Add { .. } => (String::new(), 0),
            KeyDialogMode::Rotate(name) => (name.to_string(), ES_READONLY as u32),
        };
        ui.label(NAME_LABEL, text.field_name, (16, 18, 100, 20));
        ui.edit(
            NAME,
            &name,
            (124, 16, 320, 24),
            ES_LOWERCASE as u32 | read_only,
        );
        ui.label(SECRET_LABEL, text.field_key, (16, 52, 100, 20));
        ui.edit(SECRET, "", (124, 50, 320, 24), ES_PASSWORD as u32);
        ui.label(SUMMARY, "", (124, 78, 320, 18));
        ui.label(EXPIRY_LABEL, text.field_expiry, (16, 106, 100, 20));
        ui.date(EXPIRY, (124, 104, 180, 24));
        ui.set_date(EXPIRY, None);
        ui.label(EXPIRY_HINT, text.expiry_hint, (124, 132, 320, 18));
        ui.checkbox(
            MAKE_DEFAULT,
            text.make_default,
            (16, 160, 428, 22),
            self.make_default,
        );
        // Replacing the default key keeps it the default (`save_key` never clears it), so
        // the box would offer a choice that does nothing.
        if matches!(self.mode, KeyDialogMode::Rotate(_)) && self.make_default {
            ui.enable(MAKE_DEFAULT, false);
        }
        ui.checkbox(
            CLEAR_CLIPBOARD,
            text.clear_clipboard,
            (16, 186, 428, 22),
            true,
        );
        ui.label(MESSAGE, "", (16, 214, 428, 36));
        ok_cancel(ui, 256, WIDTH, text.button_save);
        ui.focus(match self.mode {
            KeyDialogMode::Add { .. } => NAME,
            KeyDialogMode::Rotate(_) => SECRET,
        });
    }

    fn command(&mut self, ui: &Controls, id: i32, code: u32) -> Option<bool> {
        if id == SECRET && code == EN_CHANGE {
            ui.set_text(SUMMARY, &summary_text(ui.secret(SECRET).as_ref()));
        }
        None
    }

    fn accept(&mut self, ui: &Controls) -> bool {
        let text = t();
        let name = match &self.mode {
            KeyDialogMode::Rotate(name) => name.clone(),
            KeyDialogMode::Add { existing } => match KeyName::parse(ui.text(NAME).trim()) {
                Some(name) if existing.contains(&name) => {
                    let message = fill(text.key_exists, &[("name", name.as_str())]);
                    return self.refuse(ui, NAME, &message);
                }
                Some(name) => name,
                None => return self.refuse(ui, NAME, text.invalid_key_name),
            },
        };
        let Some(secret) = ui.secret(SECRET) else {
            return self.refuse(ui, SECRET, text.key_input_invalid);
        };
        let probe = busy(ui.window, || GpuTwProber.probe(&secret));
        if probe == Probe::Rejected
            && ask(
                ui.window,
                text.rejected_title,
                text.rejected_question,
                &[text.button_back, text.button_save_anyway],
                0,
            ) != Some(1)
        {
            ui.focus(SECRET);
            return false;
        }
        ui.clear(SECRET);
        self.result = Some(KeyDialogResult {
            key: NewKey {
                name,
                secret,
                expires: ui.date_value(EXPIRY),
                make_default: ui.checked(MAKE_DEFAULT),
            },
            probe: (probe != Probe::Unreachable).then_some(probe),
            clear_clipboard: ui.checked(CLEAR_CLIPBOARD),
        });
        true
    }

    fn cancel(&mut self, ui: &Controls) {
        ui.clear(SECRET);
    }
}

/// `make_default` sets the initial state of the "default key" check box.
pub fn show(owner: HWND, mode: KeyDialogMode, make_default: bool) -> Option<KeyDialogResult> {
    let mut dialog = KeyDialog {
        mode,
        make_default,
        result: None,
    };
    run_modal(owner, &mut dialog);
    dialog.result
}
