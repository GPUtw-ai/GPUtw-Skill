//! The Skill tab of the GPUtw MCP manager window.

use crate::data::DataDir;
use crate::gui::dialogs::ok_cancel;
use crate::gui::form::{run_modal, Controls, Form, Rect};
use crate::gui::{busy, list};
use crate::skill::bundle::Bundle;
use crate::skill::engine::{
    BulkUpdate, CopyResult, ProjectReport, ProjectStatus, SkillError, SkillService,
};
use crate::skill::layout::{labels, Agent};
use crate::skill::plan::Force;
use crate::text::{fill, t};
use crate::win::{message_box, wide};
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::ptr::null;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
};
use windows_sys::Win32::UI::Controls::{
    LVS_NOSORTHEADER, LVS_REPORT, LVS_SHOWSELALWAYS, LVS_SINGLESEL, WC_LISTVIEWW,
};
use windows_sys::Win32::UI::Shell::{
    SHBrowseForFolderW, SHGetPathFromIDListEx, ShellExecuteW, BIF_NEWDIALOGSTYLE,
    BIF_RETURNONLYFSDIRS, BROWSEINFOW, GPFIDL_DEFAULT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MB_ICONINFORMATION, MB_ICONWARNING, SW_SHOWNORMAL, WS_EX_CLIENTEDGE, WS_TABSTOP,
};

pub(crate) const INTRO: i32 = 40;
pub(crate) const NOTE: i32 = 41;
pub(crate) const LIST: i32 = 42;
pub(crate) const INSTALL: i32 = 43;
pub(crate) const UPDATE: i32 = 44;
pub(crate) const UPDATE_ALL: i32 = 45;
pub(crate) const PIN: i32 = 46;
pub(crate) const OPEN: i32 = 47;
pub(crate) const CONTROLS: [i32; 8] = [INTRO, NOTE, LIST, INSTALL, UPDATE, UPDATE_ALL, PIN, OPEN];
/// Project list column widths at 96 DPI before any row is shown.
const COLUMNS: [i32; 4] = [300, 170, 200, 94];
/// Room a list cell needs around its text, at 96 DPI.
const CELL_PADDING: i32 = 14;
/// The project column never gets narrower than this to make room for the others.
const MIN_PROJECT: i32 = 220;
/// No other column grows wider than this.
const MAX_OTHER: i32 = 240;
const BUTTONS: [i32; 5] = [INSTALL, UPDATE, UPDATE_ALL, PIN, OPEN];
pub(crate) const WIDTH: i32 = 840;
const HIDDEN: Rect = (0, 0, 0, 0);

const AGENT_LABEL: i32 = 300;
const AGENT_ERROR: i32 = 301;
const AGENT_BOXES: [i32; 3] = [302, 303, 304];
const AGENT_WIDTH: i32 = 420;

/// Rows the list shows before it needs a vertical scroll bar.
const VISIBLE_ROWS: usize = 13;

/// The width the columns share: the list, as `layout` places it, less its border and, when
/// `rows` do not all fit, a vertical scroll bar.
fn list_width(rows: usize) -> i32 {
    let scroll_bar = if rows > VISIBLE_ROWS { 20 } else { 0 };
    WIDTH - 32 - 6 - scroll_bar
}

/// Column widths for `natural` text widths within `total`: every column but the first keeps
/// its natural width up to `MAX_OTHER`, and the first takes what is left, at least
/// `MIN_PROJECT`.
fn fit(natural: &[i32], total: i32) -> Vec<i32> {
    let others: Vec<i32> = natural.iter().skip(1).map(|&w| w.min(MAX_OTHER)).collect();
    let first = (total - others.iter().sum::<i32>()).max(MIN_PROJECT);
    std::iter::once(first).chain(others).collect()
}

struct Row {
    path: PathBuf,
    pinned: bool,
    /// A copy comes from a newer package, so Update would refuse; going back is CLI-only.
    newer: bool,
    cells: Vec<String>,
}

impl Row {
    fn new(path: PathBuf, status: Result<ProjectStatus, SkillError>) -> Self {
        let text = t();
        let shown = path.display().to_string();
        match status {
            Ok(status) => Self {
                pinned: status.pinned,
                newer: status.newer_than_package(),
                cells: vec![
                    shown,
                    labels(&status.agents()),
                    status.version_label(text),
                    status.state().label(text).to_owned(),
                ],
                path,
            },
            Err(error) => Self {
                pinned: false,
                newer: false,
                cells: vec![shown, String::new(), String::new(), error.to_string()],
                path,
            },
        }
    }
}

pub(crate) struct SkillTab {
    bundle: Result<Bundle, String>,
    rows: Vec<Row>,
}

impl SkillTab {
    pub(crate) fn new() -> Self {
        let bundle = Bundle::beside_exe().map_err(|error| {
            fill(
                t().skill_bundle_unavailable,
                &[("error", &error.to_string())],
            )
        });
        Self {
            bundle,
            rows: Vec::new(),
        }
    }

    pub(crate) fn owns(id: i32) -> bool {
        CONTROLS.contains(&id)
    }

    pub(crate) fn build(&self, ui: &Controls) {
        let text = t();
        ui.label(INTRO, text.skill_intro, HIDDEN);
        let note = self.bundle.as_ref().err().map_or("", String::as_str);
        ui.label(NOTE, note, HIDDEN);
        let projects = ui.add(
            WC_LISTVIEWW,
            "",
            WS_TABSTOP | LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | LVS_NOSORTHEADER,
            WS_EX_CLIENTEDGE,
            LIST,
            HIDDEN,
        );
        list::add_columns(
            projects,
            ui,
            &[
                text.skill_column_project,
                text.skill_column_agents,
                text.skill_column_version,
                text.column_status,
            ],
            &COLUMNS,
        );
        let labels = [
            text.button_skill_install,
            text.button_skill_update,
            text.button_skill_update_all,
            text.button_pin,
            text.button_open_folder,
        ];
        for (id, label) in BUTTONS.into_iter().zip(labels) {
            ui.button(id, label, HIDDEN, false);
        }
    }

    pub(crate) fn show(&self, ui: &Controls, visible: bool) {
        for id in CONTROLS {
            ui.show(id, visible);
        }
        if visible {
            ui.show(NOTE, self.bundle.is_err());
        }
    }

    /// Places the controls from `top` down and returns the bottom edge, at 96 DPI.
    pub(crate) fn layout(&self, ui: &Controls, top: i32) -> i32 {
        let inner = WIDTH - 32;
        let mut y = top;
        ui.place(INTRO, (16, y, inner, 36));
        y += 42;
        if self.bundle.is_err() {
            ui.place(NOTE, (16, y, inner, 36));
            y += 42;
        }
        ui.place(LIST, (16, y, inner, 300));
        y += 308;
        ui.button_row(&BUTTONS, (16, y), WIDTH - 16, 100) + 12
    }

    pub(crate) fn reload(&mut self, ui: &Controls, dir: &DataDir) {
        let selected = self.selected(ui).map(|row| row.path.clone());
        // Hashing every managed file can be slow on network shares or with many projects, so
        // it runs off the UI thread like the other Skill commands.
        let statuses = match &self.bundle {
            Ok(bundle) => {
                let service = SkillService { bundle, dir };
                busy(ui.window, || service.statuses())
            }
            Err(_) => Vec::new(),
        };
        self.rows = statuses
            .into_iter()
            .map(|(path, status)| Row::new(path, status))
            .collect();
        let cells: Vec<Vec<String>> = self.rows.iter().map(|row| row.cells.clone()).collect();
        list::set_rows(ui.item(LIST), &cells);
        self.fit_columns(ui);
        let index = selected.and_then(|path| self.rows.iter().position(|row| row.path == path));
        if let Some(index) = index {
            list::select(ui.item(LIST), index);
        }
        self.update_buttons(ui);
    }

    /// Sizes the AI tools, version and status columns to their text and gives the project
    /// column the rest of the list's width.
    pub(crate) fn fit_columns(&self, ui: &Controls) {
        let text = t();
        let headers = [
            text.skill_column_project,
            text.skill_column_agents,
            text.skill_column_version,
            text.column_status,
        ];
        let natural: Vec<i32> = headers
            .iter()
            .enumerate()
            .map(|(column, header)| {
                let cells = self.rows.iter().map(|row| row.cells[column].as_str());
                std::iter::once(*header)
                    .chain(cells)
                    .map(|cell| ui.text_width(cell) + CELL_PADDING)
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        let widths = fit(&natural, list_width(self.rows.len()));
        list::set_column_widths(ui.item(LIST), ui, &widths);
    }

    pub(crate) fn update_buttons(&self, ui: &Controls) {
        let ready = self.bundle.is_ok();
        let row = self.selected(ui);
        ui.enable(INSTALL, ready);
        ui.enable(UPDATE_ALL, ready && !self.rows.is_empty());
        ui.enable(UPDATE, ready && can_update(row));
        ui.enable(PIN, ready && row.is_some());
        ui.enable(OPEN, row.is_some());
        let text = t();
        let pin = if row.is_some_and(|row| row.pinned) {
            text.button_unpin
        } else {
            text.button_pin
        };
        ui.set_text(PIN, pin);
    }

    pub(crate) fn command(&mut self, ui: &Controls, dir: &DataDir, id: i32) {
        if id == OPEN {
            self.open_folder(ui);
            return;
        }
        let Ok(bundle) = self.bundle.clone() else {
            return;
        };
        let service = SkillService {
            bundle: &bundle,
            dir,
        };
        match id {
            INSTALL => self.install(ui, &service),
            UPDATE => self.update(ui, &service),
            UPDATE_ALL => self.update_all(ui, &service),
            PIN => self.toggle_pin(ui, &service),
            _ => return,
        }
        self.reload(ui, dir);
    }

    fn selected(&self, ui: &Controls) -> Option<&Row> {
        list::selected(ui.item(LIST)).and_then(|index| self.rows.get(index))
    }

    fn install(&self, ui: &Controls, service: &SkillService) {
        let text = t();
        let Some(folder) = pick_folder(ui.window, text.skill_pick_folder) else {
            return;
        };
        let Some(agents) = choose_agents(ui.window) else {
            return;
        };
        match busy(ui.window, || service.install(&folder, &agents)) {
            Ok(report) => {
                let message = installed_message(&report);
                notify(ui, &with_kept(message, &[&report]), false);
            }
            Err(error) => notify(ui, &error.to_string(), true),
        }
    }

    fn update(&self, ui: &Controls, service: &SkillService) {
        let Some(path) = self.selected(ui).map(|row| row.path.clone()) else {
            return;
        };
        match busy(ui.window, || service.update(&path, &Force::Nothing)) {
            Ok(report) => {
                let message = fill(
                    t().skill_updated_notice,
                    &[
                        ("path", &report.path.display().to_string()),
                        ("version", &report.version),
                    ],
                );
                notify(ui, &with_kept(message, &[&report]), false);
            }
            Err(error) => notify(ui, &error.to_string(), true),
        }
    }

    fn update_all(&self, ui: &Controls, service: &SkillService) {
        let outcome = busy(ui.window, || service.update_all(&Force::Nothing));
        let (message, warning) = update_all_message(&outcome);
        notify(ui, &message, warning);
    }

    fn toggle_pin(&self, ui: &Controls, service: &SkillService) {
        let Some(row) = self.selected(ui) else {
            return;
        };
        if let Err(error) = service.set_pinned(&row.path, !row.pinned) {
            notify(ui, &error.to_string(), true);
        }
    }

    fn open_folder(&self, ui: &Controls) {
        let Some(row) = self.selected(ui) else {
            return;
        };
        let verb = wide("open");
        let folder = wide(&row.path.display().to_string());
        unsafe {
            ShellExecuteW(
                ui.window,
                verb.as_ptr(),
                folder.as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            )
        };
    }
}

/// Update is refused for a project with a copy from a newer package; going back is CLI-only.
fn can_update(row: Option<&Row>) -> bool {
    row.is_some_and(|row| !row.newer)
}

/// The "Update all" summary, and whether it is a warning: only failures are.
fn update_all_message(outcome: &BulkUpdate) -> (String, bool) {
    let text = t();
    let mut message = fill(
        text.skill_updated_all_notice,
        &[
            ("count", &outcome.updated.len().to_string()),
            ("skipped", &outcome.skipped.len().to_string()),
        ],
    );
    for path in &outcome.newer {
        message.push('\n');
        message.push_str(&fill(
            text.skill_skipped_newer_notice,
            &[("path", &path.display().to_string())],
        ));
    }
    for (path, error) in &outcome.failed {
        message.push('\n');
        message.push_str(&fill(
            text.skill_failed_notice,
            &[
                ("path", &path.display().to_string()),
                ("error", &error.to_string()),
            ],
        ));
    }
    let reports: Vec<&ProjectReport> = outcome.updated.iter().collect();
    (with_kept(message, &reports), !outcome.failed.is_empty())
}

/// Appends the kept files of every report, each with its project folder.
/// "Installed", or, when every copy was already there and nothing was written, a pointer to
/// Update.
fn installed_message(report: &ProjectReport) -> String {
    let text = t();
    let path = report.path.display().to_string();
    let unchanged = report
        .copies
        .iter()
        .all(|copy| copy.result == CopyResult::AlreadyInstalled);
    if unchanged {
        fill(text.skill_already_notice, &[("path", &path)])
    } else {
        fill(
            text.skill_installed_notice,
            &[("version", &report.version), ("path", &path)],
        )
    }
}

fn with_kept(mut message: String, reports: &[&ProjectReport]) -> String {
    let files: Vec<String> = reports
        .iter()
        .flat_map(|report| {
            report
                .kept()
                .into_iter()
                .map(|file| format!("{} › {file}", report.path.display()))
        })
        .collect();
    if !files.is_empty() {
        message.push_str("\n\n");
        message.push_str(&fill(
            t().skill_kept_notice,
            &[("files", &files.join("\n"))],
        ));
    }
    message
}

fn notify(ui: &Controls, message: &str, warning: bool) {
    let style = if warning {
        MB_ICONWARNING
    } else {
        MB_ICONINFORMATION
    };
    message_box(ui.window, t().manager_title, message, style);
}

/// The classic folder picker; it needs only shell32 and COM, both from System32.
fn pick_folder(owner: HWND, title: &str) -> Option<PathBuf> {
    let title = wide(title);
    let flags = (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32;
    let initialized = unsafe { CoInitializeEx(null(), flags) } >= 0;
    let info = BROWSEINFOW {
        hwndOwner: owner,
        lpszTitle: title.as_ptr(),
        ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
        ..Default::default()
    };
    let chosen = unsafe { SHBrowseForFolderW(&info) };
    let mut folder = None;
    if !chosen.is_null() {
        // Long paths do not fit MAX_PATH; 32,767 characters is the Windows maximum.
        let mut buffer = vec![0u16; 32_768];
        let found = unsafe {
            SHGetPathFromIDListEx(
                chosen,
                buffer.as_mut_ptr(),
                buffer.len() as u32,
                GPFIDL_DEFAULT,
            )
        };
        if found == 0 {
            message_box(
                owner,
                t().manager_title,
                t().skill_pick_folder_failed,
                MB_ICONWARNING,
            );
        } else {
            let length = buffer
                .iter()
                .position(|unit| *unit == 0)
                .unwrap_or(buffer.len());
            folder = Some(PathBuf::from(OsString::from_wide(&buffer[..length])));
        }
        unsafe { CoTaskMemFree(chosen.cast_const().cast()) };
    }
    if initialized {
        unsafe { CoUninitialize() };
    }
    folder
}

struct AgentForm {
    agents: Vec<Agent>,
}

impl Form for AgentForm {
    fn title(&self) -> String {
        t().skill_agents_title.to_owned()
    }

    fn size(&self) -> (i32, i32) {
        (AGENT_WIDTH, 200)
    }

    fn create(&mut self, ui: &Controls) {
        let text = t();
        ui.label(
            AGENT_LABEL,
            text.skill_agents_label,
            (16, 16, AGENT_WIDTH - 32, 36),
        );
        for (index, (id, agent)) in AGENT_BOXES.into_iter().zip(Agent::ALL).enumerate() {
            let top = 58 + index as i32 * 24;
            ui.checkbox(id, agent.label(), (16, top, AGENT_WIDTH - 32, 20), true);
        }
        ui.label(AGENT_ERROR, "", (16, 132, AGENT_WIDTH - 32, 18));
        ok_cancel(ui, 156, AGENT_WIDTH, text.button_ok);
        ui.focus(AGENT_BOXES[0]);
    }

    fn accept(&mut self, ui: &Controls) -> bool {
        self.agents = AGENT_BOXES
            .into_iter()
            .zip(Agent::ALL)
            .filter(|(id, _)| ui.checked(*id))
            .map(|(_, agent)| agent)
            .collect();
        if self.agents.is_empty() {
            ui.set_text(AGENT_ERROR, t().skill_agents_none);
            return false;
        }
        true
    }
}

/// Claude Code, Codex and Gemini CLI, all checked at first.
fn choose_agents(owner: HWND) -> Option<Vec<Agent>> {
    let mut form = AgentForm { agents: Vec::new() };
    run_modal(owner, &mut form).then_some(form.agents)
}

#[cfg(test)]
mod tests {
    use super::{can_update, installed_message, update_all_message, with_kept, Row};
    use crate::skill::engine::{BulkUpdate, CopyReport, CopyResult, ProjectReport, SkillError};
    use crate::skill::layout::{Agent, CopyKind};
    use crate::skill::plan::{Action, Step};
    use crate::text::{fill, t};
    use std::path::PathBuf;

    #[test]
    fn the_project_column_takes_the_room_the_others_leave() {
        assert_eq!(
            super::fit(&[500, 180, 200, 90], 760),
            vec![290, 180, 200, 90]
        );
        // Overlong columns are capped, and the project column keeps its minimum.
        assert_eq!(
            super::fit(&[500, 400, 300, 90], 600),
            vec![super::MIN_PROJECT, super::MAX_OTHER, super::MAX_OTHER, 90]
        );
    }

    #[test]
    fn kept_files_are_listed_with_their_project() {
        let report = ProjectReport {
            path: PathBuf::from(r"C:\work\demo"),
            version: "1.4.0".into(),
            copies: vec![CopyReport {
                kind: CopyKind::Agents,
                agents: vec![Agent::Codex],
                result: CopyResult::Updated,
                steps: vec![Step {
                    dest: ".agents/skills/gputw/SKILL.md".into(),
                    action: Action::KeepChanged,
                    source: Some("SKILL.md".into()),
                    recorded: None,
                }],
            }],
        };
        let files = r"C:\work\demo › .agents/skills/gputw/SKILL.md";
        assert_eq!(
            with_kept("done".into(), &[&report]),
            format!(
                "done\n\n{}",
                fill(t().skill_kept_notice, &[("files", files)])
            )
        );
        assert_eq!(with_kept("done".into(), &[]), "done");
    }

    #[test]
    fn installs_that_change_nothing_point_to_update() {
        let copy = |kind, result| CopyReport {
            kind,
            agents: vec![],
            result,
            steps: vec![],
        };
        let mut report = ProjectReport {
            path: PathBuf::from(r"C:\work\demo"),
            version: "1.4.0".into(),
            copies: vec![
                copy(CopyKind::Claude, CopyResult::AlreadyInstalled),
                copy(CopyKind::Agents, CopyResult::AlreadyInstalled),
            ],
        };
        let path = [("path", r"C:\work\demo")];
        assert_eq!(
            installed_message(&report),
            fill(t().skill_already_notice, &path)
        );
        report.copies[1].result = CopyResult::Installed;
        assert_eq!(
            installed_message(&report),
            fill(t().skill_installed_notice, &[("version", "1.4.0"), path[0]])
        );
    }

    #[test]
    fn newer_projects_cannot_be_updated_and_are_skipped_without_a_warning() {
        let row = |newer| Row {
            path: PathBuf::from(r"C:\work\demo"),
            pinned: false,
            newer,
            cells: vec![],
        };
        assert!(can_update(Some(&row(false))));
        assert!(!can_update(Some(&row(true))));
        assert!(!can_update(None));

        let text = t();
        let mut outcome = BulkUpdate {
            updated: vec![],
            failed: vec![],
            skipped: vec![PathBuf::from(r"C:\work\pinned")],
            newer: vec![PathBuf::from(r"C:\work\demo")],
        };
        let counts = fill(
            text.skill_updated_all_notice,
            &[("count", "0"), ("skipped", "1")],
        );
        let newer = fill(
            text.skill_skipped_newer_notice,
            &[("path", r"C:\work\demo")],
        );
        assert_eq!(
            update_all_message(&outcome),
            (format!("{counts}\n{newer}"), false)
        );
        let missing = PathBuf::from(r"C:\work\gone");
        outcome
            .failed
            .push((missing.clone(), SkillError::Missing(missing)));
        let (message, warning) = update_all_message(&outcome);
        assert!(warning);
        assert!(message.starts_with(&format!("{counts}\n{newer}\n")));
    }
}
