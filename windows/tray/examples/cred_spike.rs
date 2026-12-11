//! Checks whether a process can read Windows Credential Manager.
//!
//! `cred_spike write` stores a throwaway generic credential, `cred_spike read [<report>
//! [<control-file>]]` reads it and prints (and optionally writes) a JSON line,
//! `cred_spike window` shows a message box, and `cred_spike delete` removes the credential.
//! Every line also names the account (user SID) and integrity level the process runs as.
//! When `<control-file>` is given, `read` also tries to create it; a working sandbox must
//! refuse that write when the file is outside the workspace.

use std::env;
use std::fs;
use std::process::ExitCode;
use std::ptr::null_mut;
use windows_sys::core::PWSTR;
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, LocalFree, HANDLE};
use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows_sys::Win32::Security::Credentials::{
    CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE,
    CRED_TYPE_GENERIC,
};
use windows_sys::Win32::Security::{
    GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TokenIntegrityLevel,
    TokenUser, PSID, TOKEN_INFORMATION_CLASS, TOKEN_MANDATORY_LABEL, TOKEN_QUERY, TOKEN_USER,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_OK, MB_TOPMOST};

const TARGET: &str = "GPUtw MCP spike/credread";
const VALUE: &str = "gputw-spike-value";

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn write() -> u32 {
    let mut target = wide(TARGET);
    let mut user = wide("spike");
    let mut blob: Vec<u8> = VALUE.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let credential = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: target.as_mut_ptr(),
        CredentialBlobSize: blob.len() as u32,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        UserName: user.as_mut_ptr(),
        ..Default::default()
    };
    if unsafe { CredWriteW(&credential, 0) } == 0 {
        unsafe { GetLastError() }
    } else {
        0
    }
}

fn read() -> (u32, usize) {
    let target = wide(TARGET);
    let mut credential: *mut CREDENTIALW = null_mut();
    if unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut credential) } == 0 {
        return (unsafe { GetLastError() }, 0);
    }
    let size = unsafe { (*credential).CredentialBlobSize } as usize;
    unsafe { CredFree(credential.cast_const().cast()) };
    (0, size)
}

fn delete() -> u32 {
    let target = wide(TARGET);
    if unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) } == 0 {
        unsafe { GetLastError() }
    } else {
        0
    }
}

fn window() -> u32 {
    let text = wide(
        "cred_spike: if you can read this, windows from this process reach your desktop. Click OK.",
    );
    let title = wide("cred_spike");
    unsafe {
        MessageBoxW(
            null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_TOPMOST,
        )
    };
    0
}

fn token_information(class: TOKEN_INFORMATION_CLASS) -> Option<Vec<u64>> {
    let mut token: HANDLE = null_mut();
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return None;
    }
    let mut buffer = vec![0u64; 64];
    let mut length = 0;
    let ok = unsafe {
        GetTokenInformation(
            token,
            class,
            buffer.as_mut_ptr().cast(),
            (buffer.len() * 8) as u32,
            &mut length,
        )
    };
    unsafe { CloseHandle(token) };
    (ok != 0).then_some(buffer)
}

fn sid_text(sid: PSID) -> String {
    let mut text: PWSTR = null_mut();
    if unsafe { ConvertSidToStringSidW(sid, &mut text) } == 0 {
        return "unknown".to_owned();
    }
    let length = (0..)
        .take_while(|&index| unsafe { *text.add(index) } != 0)
        .count();
    let value = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, length) });
    unsafe { LocalFree(text.cast()) };
    value
}

/// The user SID and the integrity level RID (0x2000 medium, 0x1000 low, 0x3000 high).
fn identity() -> (String, String) {
    let user = token_information(TokenUser).map_or_else(
        || "unknown".to_owned(),
        |buffer| sid_text(unsafe { (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid }),
    );
    let integrity = token_information(TokenIntegrityLevel).map_or_else(
        || "unknown".to_owned(),
        |buffer| unsafe {
            let sid = (*buffer.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid;
            let count = u32::from(*GetSidSubAuthorityCount(sid));
            format!(
                "0x{:04X}",
                *GetSidSubAuthority(sid, count.saturating_sub(1))
            )
        },
    );
    (user, integrity)
}

fn control_write(path: &str) -> String {
    match fs::write(path, "sandbox control") {
        Ok(()) => {
            let _ = fs::remove_file(path);
            "written".to_owned()
        }
        Err(error) => format!("refused:{}", error.raw_os_error().unwrap_or(-1)),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let (action, error, size) = match args.first().map(String::as_str) {
        Some("write") => ("write", write(), 0),
        Some("read") => {
            let (error, size) = read();
            ("read", error, size)
        }
        Some("window") => ("window", window(), 0),
        Some("delete") => ("delete", delete(), 0),
        _ => {
            eprintln!(
                "Usage: cred_spike write | read [<report-file> [<control-file>]] | window | delete"
            );
            return ExitCode::from(2);
        }
    };
    let (user, integrity) = identity();
    let control = match (action, args.get(2)) {
        ("read", Some(path)) => control_write(path),
        _ => "skipped".to_owned(),
    };
    let report = format!(
        "{{\"action\":\"{action}\",\"error\":{error},\"blobBytes\":{size},\"pid\":{},\"user\":\"{user}\",\"integrity\":\"{integrity}\",\"controlWrite\":\"{control}\"}}",
        std::process::id()
    );
    println!("{report}");
    if let Some(path) = args.get(1) {
        if let Err(write_error) = fs::write(path, &report) {
            eprintln!("Could not write {path}: {write_error}");
            return ExitCode::FAILURE;
        }
    }
    if error == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
