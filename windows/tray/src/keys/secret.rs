//! An API key in memory: zeroed on drop and shown only by its last four characters.

use std::ffi::OsString;
use std::fmt;
use std::ptr;
use std::sync::atomic::{compiler_fence, Ordering};

const MAX_CHARS: usize = 512;

pub struct Secret(String);

impl Secret {
    pub fn new(value: String) -> Option<Self> {
        let secret = Self(value);
        (!secret.0.is_empty() && !secret.0.contains('\0')).then_some(secret)
    }

    pub fn from_input(raw: &str) -> Option<Self> {
        let secret = Self::new(clean_pasted(raw))?;
        (secret.0.len() <= MAX_CHARS && secret.0.bytes().all(|byte| byte.is_ascii_graphic()))
            .then_some(secret)
    }

    pub fn from_env(value: OsString) -> Option<Self> {
        Self::new(value.into_string().ok()?)
    }

    pub fn expose(&self) -> &str {
        &self.0
    }

    pub fn tail(&self) -> String {
        let count = self.char_count();
        self.0.chars().skip(count.saturating_sub(4)).collect()
    }

    pub fn char_count(&self) -> usize {
        self.0.chars().count()
    }

    pub fn summary(&self) -> String {
        format!("{}…{}", visible_prefix(&self.0), self.tail())
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        zero_bytes(unsafe { self.0.as_mut_vec() });
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Secret(…{})", self.tail())
    }
}

pub fn zero_bytes(buffer: &mut [u8]) {
    for byte in buffer.iter_mut() {
        unsafe { ptr::write_volatile(byte, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

pub fn zero_wide(buffer: &mut [u16]) {
    for unit in buffer.iter_mut() {
        unsafe { ptr::write_volatile(unit, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

/// Removes what people paste around a key: a byte order mark, quotes, `GPUTW_API_KEY=`,
/// `Bearer ` and spaces.
pub fn clean_pasted(raw: &str) -> String {
    let raw = raw.strip_prefix('\u{FEFF}').unwrap_or(raw);
    let mut text = strip_quotes(raw);
    if let Some(rest) = strip_prefix_ignore_case(text, "GPUTW_API_KEY=") {
        text = strip_quotes(rest);
    }
    if let Some(rest) = strip_prefix_ignore_case(text, "Bearer ") {
        text = strip_quotes(rest);
    }
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn strip_quotes(text: &str) -> &str {
    let text = text.trim();
    for quote in ['"', '\'', '`'] {
        if text.len() >= 2 && text.starts_with(quote) && text.ends_with(quote) {
            return text[1..text.len() - 1].trim();
        }
    }
    text
}

fn strip_prefix_ignore_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

/// `gputw_<kind>_` when the key has that shape; nothing else from the start of the key.
fn visible_prefix(key: &str) -> &str {
    let Some(rest) = key.strip_prefix("gputw_") else {
        return "";
    };
    match rest.find('_') {
        Some(end) if end <= 8 && rest[..end].bytes().all(|byte| byte.is_ascii_lowercase()) => {
            &key[..6 + end + 1]
        }
        _ => "gputw_",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasted_text_is_cleaned() {
        for raw in [
            "gputw_live_abc123",
            "  gputw_live_abc123\r\n",
            "\"gputw_live_abc123\"",
            "'gputw_live_abc123'",
            "GPUTW_API_KEY=gputw_live_abc123",
            "gputw_api_key=\"gputw_live_abc123\"",
            "Bearer gputw_live_abc123",
            "bearer 'gputw_live_abc123'",
            "gputw_live_ abc123",
            "\u{FEFF}gputw_live_abc123\r\n",
            "\u{FEFF}GPUTW_API_KEY=gputw_live_abc123",
        ] {
            assert_eq!(clean_pasted(raw), "gputw_live_abc123", "{raw:?}");
        }
    }

    #[test]
    fn input_must_be_visible_ascii() {
        assert!(Secret::from_input("").is_none());
        assert!(Secret::from_input("   ").is_none());
        assert!(Secret::from_input("gputw_live_金鑰").is_none());
        assert!(Secret::from_input(&"a".repeat(513)).is_none());
        assert!(Secret::from_input("gputw_live_ok").is_some());
    }

    #[test]
    fn only_the_tail_is_shown() {
        let secret = Secret::from_input("gputw_live_abcdefgh1234").unwrap();
        assert_eq!(secret.tail(), "1234");
        assert_eq!(secret.summary(), "gputw_live_…1234");
        assert_eq!(secret.char_count(), 23);
        assert_eq!(format!("{secret:?}"), "Secret(…1234)");
        let other = Secret::from_input("abc").unwrap();
        assert_eq!(other.tail(), "abc");
        assert_eq!(other.summary(), "…abc");
        let unusual = Secret::from_input("gputw_live_ab_cd_9999").unwrap();
        assert_eq!(unusual.summary(), "gputw_live_…9999");
    }

    #[test]
    fn zeroing_clears_buffers() {
        let mut bytes = *b"secret";
        zero_bytes(&mut bytes);
        assert_eq!(bytes, [0; 6]);
        let mut units = [1u16, 2, 3];
        zero_wide(&mut units);
        assert_eq!(units, [0; 3]);
    }
}
