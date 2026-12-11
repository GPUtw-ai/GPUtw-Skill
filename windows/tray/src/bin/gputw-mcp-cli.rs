use gputw_mcp::{cli, win};
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    if let Err(error) = win::harden_dll_search() {
        eprintln!("gputw-mcp-cli: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::from(cli::main(env::args_os().skip(1).collect()))
}
