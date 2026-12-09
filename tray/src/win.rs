//! Small Win32 helpers shared by every mode.

use std::io;
use std::mem::size_of_val;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{
    CloseHandle, LocalFree, ERROR_SUCCESS, HANDLE, HWND, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::Security::Authorization::{GetSecurityInfo, SE_KERNEL_OBJECT};
use windows_sys::Win32::Security::{
    EqualSid, GetTokenInformation, TokenOwner, TokenUser, OWNER_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR, PSID, TOKEN_QUERY,
};
use windows_sys::Win32::System::LibraryLoader::{
    SetDefaultDllDirectories, LOAD_LIBRARY_SEARCH_SYSTEM32,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, GetCurrentProcess, OpenProcess, OpenProcessToken, SetEvent, WaitForSingleObject,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowThreadProcessId, MessageBoxW, MESSAGEBOX_RESULT, MESSAGEBOX_STYLE,
};

/// An owned kernel handle, stored as an integer so it can cross threads.
pub struct Handle(usize);

impl Handle {
    pub fn new(handle: HANDLE) -> io::Result<Self> {
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(handle as usize))
    }

    pub fn raw(&self) -> HANDLE {
        self.0 as HANDLE
    }

    pub fn is_set(&self) -> io::Result<bool> {
        match unsafe { WaitForSingleObject(self.raw(), 0) } {
            WAIT_OBJECT_0 => Ok(true),
            WAIT_TIMEOUT => Ok(false),
            _ => Err(io::Error::last_os_error()),
        }
    }

    pub fn signal(&self) {
        unsafe { SetEvent(self.raw()) };
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.raw()) };
    }
}

/// A manual-reset event that starts unsignaled.
pub fn event(name: Option<&[u16]>) -> io::Result<Handle> {
    Handle::new(unsafe { CreateEventW(null(), 1, 0, name.map_or(null(), <[u16]>::as_ptr)) })
}

struct Descriptor(PSECURITY_DESCRIPTOR);

impl Drop for Descriptor {
    fn drop(&mut self) {
        unsafe { LocalFree(self.0) };
    }
}

/// Named objects are shared by every launcher in the logon session. Another account that
/// creates them first could otherwise hold the shutdown event or the tray mutex.
pub fn shared(object: Handle) -> io::Result<Handle> {
    unsafe {
        let mut owner: PSID = null_mut();
        let mut descriptor: PSECURITY_DESCRIPTOR = null_mut();
        let status = GetSecurityInfo(
            object.raw(),
            SE_KERNEL_OBJECT,
            OWNER_SECURITY_INFORMATION,
            &mut owner,
            null_mut(),
            null_mut(),
            null_mut(),
            &mut descriptor,
        );
        if status != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(status as i32));
        }
        let _descriptor = Descriptor(descriptor);

        let mut token = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return Err(io::Error::last_os_error());
        }
        let token = Handle::new(token)?;
        // TOKEN_USER and TOKEN_OWNER both begin with the SID pointer. The default owner can
        // be the Administrators group for an elevated process.
        for class in [TokenUser, TokenOwner] {
            let mut buffer = [0u64; 16];
            let mut length = 0;
            if GetTokenInformation(
                token.raw(),
                class,
                buffer.as_mut_ptr().cast(),
                size_of_val(&buffer) as u32,
                &mut length,
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
            if EqualSid(owner, *buffer.as_ptr().cast::<PSID>()) != 0 {
                return Ok(object);
            }
        }
    }
    Err(io::Error::other(
        "GPUtw MCP shared state in this Windows session belongs to another account",
    ))
}

/// The TOKEN_USER of a process; the user SID pointer is its first field.
fn token_user(process: HANDLE) -> io::Result<[u64; 16]> {
    let mut token = null_mut();
    if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let token = Handle::new(token)?;
    let mut buffer = [0u64; 16];
    let mut length = 0;
    if unsafe {
        GetTokenInformation(
            token.raw(),
            TokenUser,
            buffer.as_mut_ptr().cast(),
            size_of_val(&buffer) as u32,
            &mut length,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(buffer)
}

/// Whether `window` belongs to a process running as this account. Like `shared` for
/// kernel objects: window classes are not securable, so another account on the same
/// desktop could register the class we look for.
pub fn window_is_ours(window: HWND) -> bool {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(window, &mut pid) };
    if pid == 0 {
        return false;
    }
    let Ok(process) =
        Handle::new(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) })
    else {
        return false;
    };
    let (Ok(theirs), Ok(ours)) = (
        token_user(process.raw()),
        token_user(unsafe { GetCurrentProcess() }),
    ) else {
        return false;
    };
    unsafe {
        EqualSid(
            *theirs.as_ptr().cast::<PSID>(),
            *ours.as_ptr().cast::<PSID>(),
        ) != 0
    }
}

/// UTF-16 with a terminating NUL.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// Copies a NUL-terminated UTF-16 string.
///
/// # Safety
///
/// `text` must be null or point to a NUL-terminated UTF-16 string.
pub unsafe fn from_wide_ptr(text: *const u16) -> String {
    if text.is_null() {
        return String::new();
    }
    let mut length = 0;
    while unsafe { *text.add(length) } != 0 {
        length += 1;
    }
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, length) })
}

/// Load DLLs requested at run time from System32 only.
pub fn harden_dll_search() -> io::Result<()> {
    if unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub fn message_box(
    owner: HWND,
    title: &str,
    text: &str,
    style: MESSAGEBOX_STYLE,
) -> MESSAGEBOX_RESULT {
    unsafe { MessageBoxW(owner, wide(text).as_ptr(), wide(title).as_ptr(), style) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, HWND_MESSAGE,
    };

    #[test]
    fn only_windows_of_this_account_are_ours() {
        assert!(!window_is_ours(null_mut()));

        let class = wide("STATIC");
        let window = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                null_mut(),
                null_mut(),
                null(),
            )
        };
        assert!(!window.is_null());
        let ours = window_is_ours(window);
        unsafe { DestroyWindow(window) };
        assert!(ours);
        // No negative case with a real window: which account owns the desktop window
        // depends on the window station the tests run in (on CI runners it is the
        // runner's own account), and a test cannot create a window as another account.
    }
}
