//! Shared code for `gputw-mcp.exe` and `gputw-mcp-cli.exe`.

// The public Win32 helpers take `HWND` and `PCWSTR` values. They are opaque handles and
// string pointers that are only passed on to Win32, never dereferenced in Rust, so marking
// every helper `unsafe` would add noise without adding safety.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

pub mod args;
pub mod cli;
pub mod clock;
pub mod connections;
pub mod console;
pub mod data;
pub mod gui;
pub mod http;
pub mod instance;
pub mod keys;
pub mod lang;
pub mod launch;
pub mod mcp_config;
pub mod notice;
pub mod platform;
pub mod session;
pub mod sha256;
pub mod skill;
pub mod text;
pub mod tray;
pub mod updates;
pub mod win;
