#![windows_subsystem = "windows"]

mod session;
mod tray;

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
        None => {
            tray::show_usage();
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("Usage: gputw-mcp.exe --stdio | --version");
            ExitCode::FAILURE
        }
    }
}
