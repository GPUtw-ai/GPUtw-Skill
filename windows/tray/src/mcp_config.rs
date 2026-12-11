//! Registration commands for MCP clients. They name a key; they never contain one.

use crate::keys::name::KeyName;
use serde_json::{json, Value};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub const SERVER_NAME: &str = "gputw";

pub fn launcher_args(key: Option<&KeyName>) -> Vec<String> {
    let mut args = vec!["--stdio".to_owned()];
    if let Some(name) = key {
        args.push("--key".to_owned());
        args.push(name.to_string());
    }
    args
}

/// A PowerShell command for Codex. The single-quoted path keeps `$` and backticks literal.
/// PowerShell also ends a single-quoted string at the typographic quotes U+2018 to U+201B,
/// so each of those is doubled like `'`.
/// The separator is quoted too: when `codex` resolves to npm's `codex.ps1` shim, PowerShell
/// would consume a bare `--` as its own end-of-parameters marker.
pub fn codex_command(launcher: &Path, key: Option<&KeyName>) -> String {
    let path: String = launcher
        .display()
        .to_string()
        .chars()
        .flat_map(|c| {
            let doubled = matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}');
            std::iter::repeat_n(c, if doubled { 2 } else { 1 })
        })
        .collect();
    format!(
        "codex mcp add {SERVER_NAME} '--' '{path}' {}",
        launcher_args(key).join(" ")
    )
}

pub fn json_config(launcher: &Path, key: Option<&KeyName>) -> Value {
    json!({
        "mcpServers": {
            "gputw": {
                "command": launcher.display().to_string(),
                "args": launcher_args(key),
            }
        }
    })
}

/// Both paths should come from `normalize` so 8.3 names and `\\?\` prefixes compare equal.
pub fn is_temporary(path: &Path, temp_dirs: &[PathBuf]) -> bool {
    let path = path.to_string_lossy().to_lowercase();
    temp_dirs.iter().any(|dir| {
        let dir = dir.to_string_lossy().trim_end_matches('\\').to_lowercase();
        !dir.is_empty() && path.starts_with(&format!("{dir}\\"))
    })
}

pub fn normalize(path: &Path) -> PathBuf {
    let resolved = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let text = resolved.to_string_lossy();
    PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text))
}

pub fn temp_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = ["TEMP", "TMP"]
        .into_iter()
        .filter_map(env::var_os)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .collect();
    dirs.push(env::temp_dir());
    dirs.into_iter().map(|dir| normalize(&dir)).collect()
}

/// True when the package runs from a temporary folder, such as a zip opened in Explorer.
pub fn in_temporary_folder(path: &Path) -> bool {
    is_temporary(&normalize(path), &temp_dirs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn school() -> KeyName {
        KeyName::parse("school").unwrap()
    }

    #[test]
    fn codex_commands_name_the_key_but_never_contain_it() {
        let launcher = Path::new(r"C:\Tools\GPUtw-MCP\gputw-mcp.exe");
        assert_eq!(
            codex_command(launcher, Some(&school())),
            r"codex mcp add gputw '--' 'C:\Tools\GPUtw-MCP\gputw-mcp.exe' --stdio --key school"
        );
        assert_eq!(
            codex_command(launcher, None),
            r"codex mcp add gputw '--' 'C:\Tools\GPUtw-MCP\gputw-mcp.exe' --stdio"
        );
        assert_eq!(
            codex_command(Path::new(r"C:\O'Neil\gputw-mcp.exe"), None),
            r"codex mcp add gputw '--' 'C:\O''Neil\gputw-mcp.exe' --stdio"
        );
        assert_eq!(
            codex_command(
                Path::new("C:\\O\u{2019}Neil\u{2018}\u{201A}\u{201B}\\gputw-mcp.exe"),
                None
            ),
            "codex mcp add gputw '--' \
             'C:\\O\u{2019}\u{2019}Neil\u{2018}\u{2018}\u{201A}\u{201A}\u{201B}\u{201B}\\gputw-mcp.exe' \
             --stdio"
        );
    }

    #[test]
    fn json_configuration_lists_the_arguments() {
        let config = json_config(Path::new(r"C:\Tools\gputw-mcp.exe"), Some(&school()));
        assert_eq!(
            config["mcpServers"]["gputw"]["command"],
            r"C:\Tools\gputw-mcp.exe"
        );
        assert_eq!(
            config["mcpServers"]["gputw"]["args"],
            json!(["--stdio", "--key", "school"])
        );
    }

    #[test]
    fn temporary_folders_are_detected_case_insensitively() {
        let temp = [PathBuf::from(r"C:\Users\me\AppData\Local\Temp\")];
        assert!(is_temporary(
            Path::new(
                r"c:\users\ME\appdata\local\temp\Temp1_GPUtw-MCP.zip\GPUtw-MCP\gputw-mcp.exe"
            ),
            &temp
        ));
        assert!(!is_temporary(
            Path::new(r"C:\Tools\GPUtw-MCP\gputw-mcp.exe"),
            &temp
        ));
        assert!(!is_temporary(
            Path::new(r"C:\Users\me\AppData\Local\Temporary\x.exe"),
            &temp
        ));
    }
}
