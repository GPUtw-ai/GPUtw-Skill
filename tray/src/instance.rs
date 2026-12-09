//! `GPUTW_MCP_INSTANCE` names an isolated test group. Shared names, files, credentials and
//! registry entries carry it so tests never touch the interactive user's state.

use std::env;
use std::io;

pub const VARIABLE: &str = "GPUTW_MCP_INSTANCE";
const MAX_LENGTH: usize = 64;

pub fn validate(value: &str) -> io::Result<Option<String>> {
    if value.len() > MAX_LENGTH
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(invalid());
    }
    Ok((!value.is_empty()).then(|| value.to_owned()))
}

pub fn current() -> io::Result<Option<String>> {
    match env::var(VARIABLE) {
        Ok(value) => validate(&value),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(env::VarError::NotUnicode(_)) => Err(invalid()),
    }
}

pub fn suffix() -> io::Result<String> {
    Ok(current()?
        .map(|name| format!(".{name}"))
        .unwrap_or_default())
}

fn invalid() -> io::Error {
    io::Error::other("Invalid GPUTW_MCP_INSTANCE")
}

#[cfg(test)]
mod tests {
    use super::validate;

    #[test]
    fn empty_instance_means_the_interactive_user() {
        assert_eq!(validate("").unwrap(), None);
    }

    #[test]
    fn instance_names_allow_letters_digits_hyphen_and_underscore() {
        assert_eq!(validate("test-1_A").unwrap(), Some("test-1_A".to_owned()));
        assert_eq!(validate(&"a".repeat(64)).unwrap(), Some("a".repeat(64)));
    }

    #[test]
    fn instance_names_reject_other_characters_and_long_values() {
        for value in ["a.b", "a b", "a\\b", "名稱", "a/b"] {
            assert!(validate(value).is_err(), "{value}");
        }
        assert!(validate(&"a".repeat(65)).is_err());
    }
}
