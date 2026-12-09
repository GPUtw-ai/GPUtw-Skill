//! HTTPS GET with WinHTTP: fixed hosts, no redirects, no cookies, 5 second timeouts.

use crate::keys::secret::{zero_wide, Secret};
use crate::win::wide;
use std::ffi::c_void;
use std::io;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Networking::WinHttp::*;

const MAX_RESPONSE: usize = 1_048_576;
const NETWORK_TIMEOUT_MS: i32 = 5_000;

pub struct Response {
    pub status: u32,
    pub body: Vec<u8>,
}

struct HttpHandle(*mut c_void);

impl HttpHandle {
    fn new(handle: *mut c_void) -> io::Result<Self> {
        if handle.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(Self(handle))
        }
    }
}

impl Drop for HttpHandle {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}

/// Request headers, zeroed on drop because they can carry the key.
struct Headers(Vec<u16>);

impl Drop for Headers {
    fn drop(&mut self) {
        zero_wide(&mut self.0);
    }
}

fn winhttp(result: i32) -> io::Result<()> {
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

pub fn get(host: &str, path: &str, bearer: Option<&Secret>) -> io::Result<Response> {
    unsafe {
        let agent = wide(concat!("GPUtw-MCP-Windows/", env!("CARGO_PKG_VERSION")));
        let session = HttpHandle::new(WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        winhttp(WinHttpSetTimeouts(
            session.0,
            NETWORK_TIMEOUT_MS,
            NETWORK_TIMEOUT_MS,
            NETWORK_TIMEOUT_MS,
            NETWORK_TIMEOUT_MS,
        ))?;
        let connection = HttpHandle::new(WinHttpConnect(session.0, wide(host).as_ptr(), 443, 0))?;
        let request = HttpHandle::new(WinHttpOpenRequest(
            connection.0,
            wide("GET").as_ptr(),
            wide(path).as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        let disabled =
            WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION | WINHTTP_DISABLE_REDIRECTS;
        winhttp(WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_DISABLE_FEATURE,
            (&raw const disabled).cast(),
            size_of::<u32>() as u32,
        ))?;
        // Reserve once so appending the key never reallocates and leaves a copy behind.
        let capacity = 128 + bearer.map_or(0, |secret| secret.expose().len());
        let mut headers = Headers(Vec::with_capacity(capacity));
        headers
            .0
            .extend("Accept: application/json\r\n".encode_utf16());
        if let Some(secret) = bearer {
            headers.0.extend("Authorization: Bearer ".encode_utf16());
            headers.0.extend(secret.expose().encode_utf16());
            headers.0.extend("\r\n".encode_utf16());
        }
        let length = headers.0.len() as u32;
        headers.0.push(0);
        winhttp(WinHttpSendRequest(
            request.0,
            headers.0.as_ptr(),
            length,
            null(),
            0,
            0,
            0,
        ))?;
        drop(headers);
        winhttp(WinHttpReceiveResponse(request.0, null_mut()))?;
        let mut status: u32 = 0;
        let mut size = size_of::<u32>() as u32;
        winhttp(WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&raw mut status).cast(),
            &mut size,
            null_mut(),
        ))?;

        let mut body = Vec::new();
        let mut chunk = [0; 8192];
        loop {
            let mut size = 0;
            winhttp(WinHttpReadData(
                request.0,
                chunk.as_mut_ptr().cast(),
                chunk.len() as u32,
                &mut size,
            ))?;
            if size == 0 {
                return Ok(Response { status, body });
            }
            if body.len() + size as usize > MAX_RESPONSE {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Response too large",
                ));
            }
            body.extend_from_slice(&chunk[..size as usize]);
        }
    }
}
