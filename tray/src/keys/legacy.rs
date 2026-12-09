//! `GPUTW_API_KEY` in the user environment (`HKCU\Environment`), the original fallback.

use crate::keys::secret::{zero_wide, Secret};
use crate::win::wide;
use std::io;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, LPARAM};
use windows_sys::Win32::System::Registry::{
    RegDeleteKeyValueW, RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
};

const ENVIRONMENT: &str = "Environment";
const VARIABLE: &str = "GPUTW_API_KEY";

pub trait LegacyEnv {
    fn read(&self) -> Option<Secret>;
    fn remove(&self) -> io::Result<()>;
}

pub struct UserEnvironment;

impl LegacyEnv for UserEnvironment {
    fn read(&self) -> Option<Secret> {
        let subkey = wide(ENVIRONMENT);
        let name = wide(VARIABLE);
        let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ;
        let mut size = 0;
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                name.as_ptr(),
                flags,
                null_mut(),
                null_mut(),
                &mut size,
            )
        };
        if status != ERROR_SUCCESS || size < 2 {
            return None;
        }
        let mut value = vec![0u16; (size as usize).div_ceil(2)];
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                name.as_ptr(),
                flags,
                null_mut(),
                value.as_mut_ptr().cast(),
                &mut size,
            )
        };
        let text = if status == ERROR_SUCCESS {
            let end = value
                .iter()
                .position(|&unit| unit == 0)
                .unwrap_or(value.len());
            String::from_utf16(&value[..end]).ok()
        } else {
            None
        };
        zero_wide(&mut value);
        Secret::new(text?)
    }

    fn remove(&self) -> io::Result<()> {
        let subkey = wide(ENVIRONMENT);
        let name = wide(VARIABLE);
        let status =
            unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, subkey.as_ptr(), name.as_ptr()) };
        if status != ERROR_SUCCESS && status != ERROR_FILE_NOT_FOUND {
            return Err(io::Error::from_raw_os_error(status as i32));
        }
        let mut result = 0;
        unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                0,
                subkey.as_ptr() as LPARAM,
                SMTO_ABORTIFHUNG,
                5_000,
                &mut result,
            )
        };
        Ok(())
    }
}

#[cfg(test)]
#[derive(Default)]
pub struct FakeLegacy {
    pub value: std::cell::RefCell<Option<String>>,
}

#[cfg(test)]
impl LegacyEnv for FakeLegacy {
    fn read(&self) -> Option<Secret> {
        self.value.borrow().clone().and_then(Secret::new)
    }

    fn remove(&self) -> io::Result<()> {
        self.value.borrow_mut().take();
        Ok(())
    }
}
