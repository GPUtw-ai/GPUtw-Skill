//! Opens the manager window or a fixed web page.

use crate::keys::resolve;
use crate::lang;
use crate::notice::NoticeAction;
use crate::platform::present::status_url;
use crate::updates::RELEASE_URL;
use crate::win::wide;
use std::env;
use std::ffi::OsString;
use std::io;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DENIED};
use windows_sys::Win32::System::Threading::{
    CreateProcessW, CREATE_BREAKAWAY_FROM_JOB, CREATE_UNICODE_ENVIRONMENT, PROCESS_INFORMATION,
    STARTUPINFOW,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, SW_SHOWNORMAL};

pub fn open_url(url: &str) {
    unsafe {
        ShellExecuteW(
            null_mut(),
            wide("open").as_ptr(),
            wide(url).as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    };
}

/// A `CreateProcessW` environment block: `NAME=value` entries sorted by name, each ending
/// in NUL, with a final NUL. `GPUTW_API_KEY` (from the MCP client) is left out: the manager
/// never needs it, and it would otherwise sit in another long-lived process and pass on to
/// anything the manager opens. `GPUTW_MCP_INSTANCE` and everything else are kept.
pub fn environment_block(variables: impl IntoIterator<Item = (OsString, OsString)>) -> Vec<u16> {
    let mut kept: Vec<(OsString, OsString)> = variables
        .into_iter()
        .filter(|(name, _)| !name.eq_ignore_ascii_case(resolve::VARIABLE))
        .collect();
    kept.sort_by_key(|(name, _)| name.to_ascii_uppercase());
    let mut block = Vec::new();
    for (name, value) in &kept {
        block.extend(name.encode_wide());
        block.push(u16::from(b'='));
        block.extend(value.encode_wide());
        block.push(0);
    }
    if kept.is_empty() {
        block.push(0);
    }
    block.push(0);
    block
}

/// Starts `gputw-mcp.exe --keys` without inheriting any handle, so the manager never
/// receives this connection's MCP pipes, and without the client's `GPUTW_API_KEY`.
pub fn open_manager() -> io::Result<()> {
    let launcher = env::current_exe()?;
    let application: Vec<u16> = launcher.as_os_str().encode_wide().chain([0]).collect();
    let mut command_line: Vec<u16> = "\""
        .encode_utf16()
        .chain(launcher.as_os_str().encode_wide())
        .chain("\" --keys".encode_utf16())
        .chain([0])
        .collect();
    let startup = STARTUPINFOW {
        cb: size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let environment = environment_block(env::vars_os());
    let mut process = PROCESS_INFORMATION::default();
    let mut create = |flags| unsafe {
        CreateProcessW(
            application.as_ptr(),
            command_line.as_mut_ptr(),
            null(),
            null(),
            0,
            flags,
            environment.as_ptr().cast(),
            null(),
            &startup,
            &mut process,
        )
    };
    // Leave the MCP client's job if it allows that, so closing the client (which may kill
    // its job) does not close the manager window too.
    let mut created = create(CREATE_UNICODE_ENVIRONMENT | CREATE_BREAKAWAY_FROM_JOB);
    if created == 0 && io::Error::last_os_error().raw_os_error() == Some(ERROR_ACCESS_DENIED as i32)
    {
        created = create(CREATE_UNICODE_ENVIRONMENT);
    }
    if created == 0 {
        return Err(io::Error::last_os_error());
    }
    unsafe {
        AllowSetForegroundWindow(process.dwProcessId);
        CloseHandle(process.hThread);
        CloseHandle(process.hProcess);
    }
    Ok(())
}

pub fn act(action: NoticeAction) {
    match action {
        NoticeAction::Nothing => {}
        NoticeAction::Releases => open_url(RELEASE_URL),
        NoticeAction::Manager => {
            let _ = open_manager();
        }
        NoticeAction::Status => open_url(&status_url(lang::content_lang())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(name: &str, value: &str) -> (OsString, OsString) {
        (name.into(), value.into())
    }

    #[test]
    fn manager_environment_leaves_out_the_api_key() {
        let block = environment_block([
            pair("PATH", r"C:\Windows"),
            pair("gputw_api_key", "gputw_live_secret1111"),
            pair("GPUTW_MCP_INSTANCE", "test"),
        ]);
        let text = String::from_utf16(&block).unwrap();
        assert_eq!(text, "GPUTW_MCP_INSTANCE=test\0PATH=C:\\Windows\0\0");
        assert_eq!(environment_block([pair("GPUTW_API_KEY", "x")]), [0, 0]);
    }
}
