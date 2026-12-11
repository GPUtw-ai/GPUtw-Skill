//! Key names: `^[a-z0-9][a-z0-9_-]{0,31}$`.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KeyName(String);

impl KeyName {
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        let first = *bytes.first()?;
        let valid = bytes.len() <= 32
            && (first.is_ascii_lowercase() || first.is_ascii_digit())
            && bytes[1..].iter().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-')
            });
        valid.then(|| Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for KeyName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::KeyName;

    #[test]
    fn valid_names() {
        for name in ["school", "a", "0", "lab-2", "my_key", &"a".repeat(32)] {
            assert_eq!(KeyName::parse(name).unwrap().as_str(), name);
        }
    }

    #[test]
    fn invalid_names() {
        for name in [
            "",
            "-a",
            "_a",
            "School",
            "a b",
            "a.b",
            "金鑰",
            &"a".repeat(33),
        ] {
            assert!(KeyName::parse(name).is_none(), "{name}");
        }
    }
}
