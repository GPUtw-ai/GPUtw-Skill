//! Small modal dialogs: a question with custom buttons, text input, a choice, a key prompt.

use crate::gui::form::{run_modal, Controls, Form};
use crate::gui::{init, wrapped_lines};
use crate::keys::name::KeyName;
use crate::keys::secret::Secret;
use crate::text::{fill, t};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Controls::EM_SETSEL;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SendMessageW, EN_CHANGE, ES_PASSWORD, IDCANCEL, IDOK,
};

const MESSAGE: i32 = 10;
const EDIT: i32 = 11;
const SUMMARY: i32 = 12;
const COMBO: i32 = 13;
const FIRST_BUTTON: i32 = 100;
const WIDTH: i32 = 420;
const BUTTON_WIDTH: i32 = 100;
const LINE_HEIGHT: i32 = 18;
/// Average Latin characters per line of a 388-pixel label at 96 DPI.
const UNITS_PER_LINE: usize = 54;

/// OK and Cancel at the bottom right. OK is the default button.
pub fn ok_cancel(ui: &Controls, top: i32, width: i32, ok_label: &str) {
    ui.button(
        IDOK,
        ok_label,
        (width - 16 - 2 * BUTTON_WIDTH - 8, top, BUTTON_WIDTH, 28),
        true,
    );
    ui.button(
        IDCANCEL,
        t().button_cancel,
        (width - 16 - BUTTON_WIDTH, top, BUTTON_WIDTH, 28),
        false,
    );
}

/// "已輸入：gputw_live_…a1b2（43 字元）", or nothing when the field is empty or invalid.
pub fn summary_text(secret: Option<&Secret>) -> String {
    secret.map_or_else(String::new, |secret| {
        fill(
            t().key_entered,
            &[
                ("summary", &secret.summary()),
                ("count", &secret.char_count().to_string()),
            ],
        )
    })
}

struct Ask<'a> {
    title: &'a str,
    message: &'a str,
    buttons: &'a [&'a str],
    default: usize,
    chosen: Option<usize>,
}

impl Ask<'_> {
    fn lines(&self) -> i32 {
        wrapped_lines(self.message, UNITS_PER_LINE).max(1)
    }
}

impl Form for Ask<'_> {
    fn title(&self) -> String {
        self.title.to_owned()
    }

    fn size(&self) -> (i32, i32) {
        (WIDTH, 16 + self.lines() * LINE_HEIGHT + 16 + 28 + 16)
    }

    fn create(&mut self, ui: &Controls) {
        let height = self.lines() * LINE_HEIGHT;
        ui.label(MESSAGE, self.message, (16, 16, WIDTH - 32, height));
        let top = 16 + height + 16;
        let count = self.buttons.len() as i32;
        for (index, label) in self.buttons.iter().enumerate() {
            let x = WIDTH - 16 - (count - index as i32) * (BUTTON_WIDTH + 8) + 8;
            ui.button(
                FIRST_BUTTON + index as i32,
                label,
                (x, top, BUTTON_WIDTH, 28),
                index == self.default,
            );
        }
        ui.focus(FIRST_BUTTON + self.default as i32);
    }

    fn command(&mut self, _ui: &Controls, id: i32, _code: u32) -> Option<bool> {
        let index = usize::try_from(id - FIRST_BUTTON)
            .ok()
            .filter(|index| *index < self.buttons.len())?;
        self.chosen = Some(index);
        Some(true)
    }

    fn accept(&mut self, _ui: &Controls) -> bool {
        self.chosen = Some(self.default);
        true
    }

    fn cancel(&mut self, _ui: &Controls) {
        self.chosen = None;
    }
}

/// Asks a question with custom buttons. Enter picks `default`; Esc returns `None`.
pub fn ask(
    owner: HWND,
    title: &str,
    message: &str,
    buttons: &[&str],
    default: usize,
) -> Option<usize> {
    let mut form = Ask {
        title,
        message,
        buttons,
        default,
        chosen: None,
    };
    run_modal(owner, &mut form);
    form.chosen
}

struct TextPrompt<'a> {
    title: &'a str,
    label: &'a str,
    initial: &'a str,
    result: Option<String>,
}

impl Form for TextPrompt<'_> {
    fn title(&self) -> String {
        self.title.to_owned()
    }

    fn size(&self) -> (i32, i32) {
        (WIDTH, 140)
    }

    fn create(&mut self, ui: &Controls) {
        ui.label(MESSAGE, self.label, (16, 16, WIDTH - 32, 36));
        let edit = ui.edit(EDIT, self.initial, (16, 56, WIDTH - 32, 24), 0);
        ok_cancel(ui, 96, WIDTH, t().button_ok);
        ui.focus(EDIT);
        unsafe { SendMessageW(edit, EM_SETSEL, 0, -1) };
    }

    fn accept(&mut self, ui: &Controls) -> bool {
        self.result = Some(ui.text(EDIT).trim().to_owned());
        true
    }
}

pub fn prompt_text(owner: HWND, title: &str, label: &str, initial: &str) -> Option<String> {
    let mut form = TextPrompt {
        title,
        label,
        initial,
        result: None,
    };
    run_modal(owner, &mut form).then_some(form.result).flatten()
}

struct Choose<'a> {
    title: &'a str,
    label: &'a str,
    items: &'a [String],
    selected: usize,
    result: Option<usize>,
}

impl Form for Choose<'_> {
    fn title(&self) -> String {
        self.title.to_owned()
    }

    fn size(&self) -> (i32, i32) {
        (WIDTH, 140)
    }

    fn create(&mut self, ui: &Controls) {
        ui.label(MESSAGE, self.label, (16, 16, WIDTH - 32, 36));
        ui.combo(COMBO, (16, 56, WIDTH - 32, 24), self.items, self.selected);
        ok_cancel(ui, 96, WIDTH, t().button_ok);
        ui.focus(COMBO);
    }

    fn accept(&mut self, ui: &Controls) -> bool {
        self.result = ui.selected(COMBO);
        true
    }
}

pub fn choose(
    owner: HWND,
    title: &str,
    label: &str,
    items: &[String],
    selected: usize,
) -> Option<usize> {
    let mut form = Choose {
        title,
        label,
        items,
        selected,
        result: None,
    };
    run_modal(owner, &mut form).then_some(form.result).flatten()
}

struct SecretPrompt<'a> {
    name: &'a KeyName,
    secret: Option<Secret>,
}

impl Form for SecretPrompt<'_> {
    fn title(&self) -> String {
        t().secret_prompt_title.to_owned()
    }

    fn size(&self) -> (i32, i32) {
        (WIDTH, 170)
    }

    fn create(&mut self, ui: &Controls) {
        let text = t();
        ui.label(
            MESSAGE,
            &fill(text.secret_prompt_label, &[("name", self.name.as_str())]),
            (16, 16, WIDTH - 32, 36),
        );
        ui.edit(EDIT, "", (16, 56, WIDTH - 32, 24), ES_PASSWORD as u32);
        ui.label(SUMMARY, "", (16, 86, WIDTH - 32, 18));
        ok_cancel(ui, 124, WIDTH, text.button_ok);
        ui.focus(EDIT);
    }

    fn command(&mut self, ui: &Controls, id: i32, code: u32) -> Option<bool> {
        if id == EDIT && code == EN_CHANGE {
            ui.set_text(SUMMARY, &summary_text(ui.secret(EDIT).as_ref()));
        }
        None
    }

    fn accept(&mut self, ui: &Controls) -> bool {
        match ui.secret(EDIT) {
            Some(secret) => {
                self.secret = Some(secret);
                ui.clear(EDIT);
                true
            }
            None => {
                ui.set_text(SUMMARY, t().key_input_invalid);
                ui.focus(EDIT);
                false
            }
        }
    }

    fn cancel(&mut self, ui: &Controls) {
        ui.clear(EDIT);
    }

    /// The CLI waits on this window. If it never reaches the user's desktop (for example a
    /// sandbox under another account), give up instead of hanging the command forever.
    fn timeout(&self) -> Option<u32> {
        Some(SECRET_PROMPT_TIMEOUT_MS)
    }
}

/// How long the masked key prompt waits before it closes as cancelled.
pub const SECRET_PROMPT_TIMEOUT_MS: u32 = 5 * 60 * 1000;

/// A masked key prompt for `gputw-mcp-cli` when standard input is not a console, so an
/// AI assistant can run the command without ever seeing the key. Closes as cancelled
/// (`None`) after `SECRET_PROMPT_TIMEOUT_MS`.
pub fn prompt_secret(owner: HWND, name: &KeyName) -> Option<Secret> {
    init();
    let mut form = SecretPrompt { name, secret: None };
    run_modal(owner, &mut form);
    form.secret
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summaries_show_only_the_tail_and_length() {
        let secret = Secret::from_input("gputw_live_abcdefgh1234").unwrap();
        assert_eq!(
            summary_text(Some(&secret)),
            fill(
                t().key_entered,
                &[("summary", "gputw_live_…1234"), ("count", "23")]
            )
        );
        assert_eq!(summary_text(None), "");
    }
}
