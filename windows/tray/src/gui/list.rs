//! ListView and tab control helpers.

use crate::gui::form::Controls;
use crate::win::wide;
use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::UI::Controls::{
    LVCF_TEXT, LVCF_WIDTH, LVCOLUMNW, LVIF_TEXT, LVIS_FOCUSED, LVIS_SELECTED, LVITEMW,
    LVM_DELETEALLITEMS, LVM_GETNEXTITEM, LVM_INSERTCOLUMNW, LVM_INSERTITEMW, LVM_SETCOLUMNWIDTH,
    LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_SETITEMSTATE, LVM_SETITEMTEXTW, LVNI_SELECTED,
    LVS_EX_FULLROWSELECT, LVS_EX_LABELTIP, TCIF_TEXT, TCITEMW, TCM_INSERTITEMW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SendMessageW;

pub fn add_tab(tab: HWND, index: usize, label: &str) {
    let mut text = wide(label);
    let item = TCITEMW {
        mask: TCIF_TEXT,
        pszText: text.as_mut_ptr(),
        ..Default::default()
    };
    unsafe { SendMessageW(tab, TCM_INSERTITEMW, index, (&raw const item) as LPARAM) };
}

/// `widths` are at 96 DPI, one per title.
pub fn add_columns(list: HWND, ui: &Controls, titles: &[&str], widths: &[i32]) {
    debug_assert_eq!(titles.len(), widths.len());
    unsafe {
        SendMessageW(
            list,
            LVM_SETEXTENDEDLISTVIEWSTYLE,
            (LVS_EX_FULLROWSELECT | LVS_EX_LABELTIP) as usize,
            (LVS_EX_FULLROWSELECT | LVS_EX_LABELTIP) as LPARAM,
        )
    };
    for (index, (title, width)) in titles.iter().zip(widths).enumerate() {
        let mut text = wide(title);
        let column = LVCOLUMNW {
            mask: LVCF_TEXT | LVCF_WIDTH,
            cx: ui.px(*width),
            pszText: text.as_mut_ptr(),
            ..Default::default()
        };
        unsafe {
            SendMessageW(
                list,
                LVM_INSERTCOLUMNW,
                index,
                (&raw const column) as LPARAM,
            )
        };
    }
}

/// Applies 96-DPI `widths` at the current DPI, after a DPI change.
pub fn set_column_widths(list: HWND, ui: &Controls, widths: &[i32]) {
    for (index, width) in widths.iter().enumerate() {
        unsafe { SendMessageW(list, LVM_SETCOLUMNWIDTH, index, ui.px(*width) as LPARAM) };
    }
}

pub fn set_rows(list: HWND, rows: &[Vec<String>]) {
    unsafe { SendMessageW(list, LVM_DELETEALLITEMS, 0, 0) };
    for (row, cells) in rows.iter().enumerate() {
        for (column, cell) in cells.iter().enumerate() {
            let message = if column == 0 {
                LVM_INSERTITEMW
            } else {
                LVM_SETITEMTEXTW
            };
            write_cell(list, message, row, column as i32, cell);
        }
    }
}

pub fn set_cell(list: HWND, row: usize, column: i32, text: &str) {
    write_cell(list, LVM_SETITEMTEXTW, row, column, text);
}

fn write_cell(list: HWND, message: u32, row: usize, column: i32, text: &str) {
    let mut text = wide(text);
    let item = LVITEMW {
        mask: LVIF_TEXT,
        iItem: row as i32,
        iSubItem: column,
        pszText: text.as_mut_ptr(),
        ..Default::default()
    };
    unsafe { SendMessageW(list, message, row, (&raw const item) as LPARAM) };
}

pub fn selected(list: HWND) -> Option<usize> {
    let index = unsafe { SendMessageW(list, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as LPARAM) };
    usize::try_from(index).ok()
}

pub fn select(list: HWND, row: usize) {
    let state = LVIS_SELECTED | LVIS_FOCUSED;
    let item = LVITEMW {
        stateMask: state,
        state,
        ..Default::default()
    };
    unsafe { SendMessageW(list, LVM_SETITEMSTATE, row, (&raw const item) as LPARAM) };
}
