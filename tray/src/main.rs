#![windows_subsystem = "windows"]

mod session;
mod tray;
mod updates;

use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    match env::args_os().nth(1).as_deref() {
        Some(arg) if arg == "--stdio" => match session::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("GPUtw MCP: {error}");
                ExitCode::FAILURE
            }
        },
        Some(arg) if arg == "--version" => {
            println!("GPUtw MCP for Windows {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some(arg) if arg == "--check-updates" => match updates::check() {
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
        None => {
            tray::show_usage();
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("Usage: gputw-mcp.exe --stdio | --version | --check-updates");
            ExitCode::FAILURE
        }
    }
}
