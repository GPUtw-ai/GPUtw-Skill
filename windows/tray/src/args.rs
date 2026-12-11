//! Command-line checks shared by both executables.

use std::ffi::OsString;

const KEY_PREFIX: &str = "gputw_live_";

/// API keys must never arrive on the command line, where other processes can read them.
pub fn contains_secret(args: &[OsString]) -> bool {
    args.iter().any(|arg| {
        arg.to_string_lossy()
            .to_ascii_lowercase()
            .contains(KEY_PREFIX)
    })
}

#[cfg(test)]
mod tests {
    use super::contains_secret;
    use std::ffi::OsString;

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn key_like_arguments_are_detected_anywhere() {
        assert!(contains_secret(&args(&["key", "add", "gputw_live_abc"])));
        assert!(contains_secret(&args(&["--key=GPUTW_LIVE_abc"])));
        assert!(contains_secret(&args(&["prefix-gputw_live_abc"])));
    }

    #[test]
    fn ordinary_arguments_pass() {
        assert!(!contains_secret(&args(&["--stdio", "--key", "school"])));
        assert!(!contains_secret(&args(&[])));
    }
}
