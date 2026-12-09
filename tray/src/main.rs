#![windows_subsystem = "windows"]

use gputw_mcp::keys::name::KeyName;
use gputw_mcp::text::t;
use gputw_mcp::{args, gui, session, updates, win};
use std::env;
use std::ffi::OsString;
use std::process::ExitCode;
use std::ptr::null_mut;
use windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONINFORMATION;

fn main() -> ExitCode {
    if let Err(error) = win::harden_dll_search() {
        eprintln!("GPUtw MCP: {error}");
        return ExitCode::FAILURE;
    }
    let arguments: Vec<OsString> = env::args_os().skip(1).collect();
    if args::contains_secret(&arguments) {
        eprintln!("GPUtw MCP: {}", t().secret_argument);
        return ExitCode::from(2);
    }
    match arguments.first().and_then(|argument| argument.to_str()) {
        Some("--stdio") => stdio(&arguments[1..]),
        Some("--version") => {
            println!("GPUtw MCP for Windows {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("--check-updates") => match updates::check() {
            Ok(report) => {
                println!("{}", report.to_json());
                if report.is_complete() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
            Err(error) => {
                eprintln!("GPUtw MCP: {error}");
                ExitCode::FAILURE
            }
        },
        Some("key" | "skill") => {
            win::message_box(null_mut(), "GPUtw MCP", t().use_cli, MB_ICONINFORMATION);
            ExitCode::from(2)
        }
        None | Some("--keys") => ExitCode::from(gui::manager::run()),
        _ => {
            eprintln!("{}", t().gui_usage);
            ExitCode::FAILURE
        }
    }
}

fn stdio(rest: &[OsString]) -> ExitCode {
    let key = match rest {
        [] => None,
        [flag, name] if flag == "--key" => match name.to_str().and_then(KeyName::parse) {
            Some(name) => Some(name),
            None => {
                eprintln!("GPUtw MCP: {}", t().invalid_key_name);
                return ExitCode::from(2);
            }
        },
        _ => {
            eprintln!("{}", t().gui_usage);
            return ExitCode::from(2);
        }
    };
    match session::run(key) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("GPUtw MCP: {error}");
            ExitCode::FAILURE
        }
    }
}
