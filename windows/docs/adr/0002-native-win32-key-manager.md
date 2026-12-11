# Native Win32 key manager, not GPUI

The key manager is a separate process with a plain Win32 window. It uses only `windows-sys`, with native controls (a ListView and `ES_PASSWORD` edit controls among them) created in code rather than from `.rc` dialog resources, so every interface string stays in one module (`text.rs`) and follows the Windows display language. The same crate also builds a console-subsystem `gputw-mcp-cli.exe` for scripting. We need a GUI only for a handful of dialogs, and the process holds secrets. The launcher was just hardened against DLL planting and environment injection, and the native controls give Chinese IME, DPI scaling and screen-reader support without extra work.

## Considered Options

- **GPUI (+ GPUI Kit)**: about 8–15 MB and 250+ crates against well under 1 MB. It is pre-1.0, and the crates.io release has been frozen since 2025-10, so it would come from a git pin or a one-person snapshot. A masked input exists only in GPUI Kit, which releases weekly. Chinese IME, DPI and screen-reader support on Windows are unproven, and release builds need `fxc.exe` from the Windows SDK. Worth revisiting only if the project grows into a full desktop app.
- **egui / iced / Slint / WebView2**: 6–8 MB and 150–500 crates for the same few dialogs. egui also needs a bundled CJK font, and Slint is GPLv3 or needs a commercial license.
- **One GUI-subsystem exe with AttachConsole for the CLI**: PowerShell does not wait for it, so output lands after the prompt, and it cannot read a secret without echoing it.
