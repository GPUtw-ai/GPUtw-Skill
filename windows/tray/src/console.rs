//! Hidden key entry on an interactive console.

use crate::keys::secret::{zero_wide, Secret};
use std::io;
use std::ptr::null;
use std::sync::atomic::{AtomicBool, Ordering};
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{ERROR_OPERATION_ABORTED, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Console::{
    FlushConsoleInputBuffer, GetConsoleMode, GetStdHandle, ReadConsoleW, SetConsoleCtrlHandler,
    SetConsoleMode, CTRL_BREAK_EVENT, CTRL_C_EVENT, ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT,
    ENABLE_PROCESSED_INPUT, STD_INPUT_HANDLE,
};

/// Set when Ctrl+C or Ctrl+Break arrives during `read_hidden`.
static CANCELLED: AtomicBool = AtomicBool::new(false);

/// Handles Ctrl+C while echo is off, so the default handler does not end the process and
/// leave the user's console without echo. `ReadConsoleW` then returns with nothing read.
/// It stays registered until the process exits: the handler runs on its own thread, and
/// removing it right after the read could let a late Ctrl+C reach the default handler.
unsafe extern "system" fn on_cancel(kind: u32) -> BOOL {
    if kind == CTRL_C_EVENT || kind == CTRL_BREAK_EVENT {
        CANCELLED.store(true, Ordering::SeqCst);
        return 1;
    }
    0
}

pub fn stdin_is_console() -> bool {
    let input = unsafe { GetStdHandle(STD_INPUT_HANDLE) };
    let mut mode = 0;
    !input.is_null()
        && input != INVALID_HANDLE_VALUE
        && unsafe { GetConsoleMode(input, &mut mode) } != 0
}

/// Reads one line with echo turned off. `Ok(None)` when the line is not a valid key;
/// `Err` of kind `Interrupted` when the user pressed Ctrl+C (the console mode is restored).
pub fn read_hidden() -> io::Result<Option<Secret>> {
    let input = unsafe { GetStdHandle(STD_INPUT_HANDLE) };
    let mut mode = 0;
    if unsafe { GetConsoleMode(input, &mut mode) } == 0 {
        return Err(io::Error::last_os_error());
    }
    CANCELLED.store(false, Ordering::SeqCst);
    unsafe { SetConsoleCtrlHandler(Some(on_cancel), 1) };
    let hidden = (mode & !ENABLE_ECHO_INPUT) | ENABLE_LINE_INPUT | ENABLE_PROCESSED_INPUT;
    if unsafe { SetConsoleMode(input, hidden) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let mut buffer = [0u16; 1_024];
    let mut read = 0;
    let succeeded = unsafe {
        ReadConsoleW(
            input,
            buffer.as_mut_ptr().cast(),
            buffer.len() as u32,
            &mut read,
            null(),
        )
    } != 0;
    let error = io::Error::last_os_error();
    unsafe {
        // Drop anything typed or pasted after the first line, such as a second line that
        // holds the key: otherwise the shell would read it, echo it and keep it in history.
        FlushConsoleInputBuffer(input);
        SetConsoleMode(input, mode);
    }
    // The handler runs on its own thread and may set the flag after ReadConsoleW returns,
    // but a cancelled read always comes back empty (Enter alone still reads "\r\n").
    let cancelled = CANCELLED.load(Ordering::SeqCst)
        || (succeeded && read == 0)
        || (!succeeded && error.raw_os_error() == Some(ERROR_OPERATION_ABORTED as i32));
    let units = &buffer[..(read as usize).min(buffer.len())];
    let complete = is_complete_line(units);
    let line = Secret::new(String::from_utf16_lossy(units));
    zero_wide(&mut buffer);
    if cancelled {
        return Err(io::Error::from(io::ErrorKind::Interrupted));
    }
    if !succeeded {
        return Err(error);
    }
    if !complete {
        return Ok(None);
    }
    Ok(line.and_then(|line| Secret::from_input(line.expose())))
}

/// A line-mode read ends with Enter. A read that filled the buffer without it was cut off,
/// so it is not taken as a key.
fn is_complete_line(units: &[u16]) -> bool {
    units.contains(&u16::from(b'\n')) || units.contains(&u16::from(b'\r'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    #[test]
    fn only_lines_ended_by_enter_are_complete() {
        assert!(is_complete_line(&wide("gputw_live_test_0001\r\n")));
        assert!(is_complete_line(&wide("\r\n")));
        assert!(!is_complete_line(&wide("gputw_live_test_0001")));
        assert!(!is_complete_line(&[]));
    }
}
