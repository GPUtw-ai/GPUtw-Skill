[![GPUtw MCP for Windows banner](assets/banner.png)](#quick-start)

# GPUtw MCP for Windows

**English** · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

[![Windows x64](https://img.shields.io/badge/Windows-x64-1769e0?style=flat-square)](#quick-start)
[![Rust MSVC](https://img.shields.io/badge/Rust-MSVC-d04a22?style=flat-square&logo=rust&logoColor=white)](#build-and-test)
[![MCP stdio](https://img.shields.io/badge/MCP-stdio-147d85?style=flat-square)](#architecture)
[![GPUtw upstream](https://img.shields.io/badge/Upstream-GPUtw-2555b3?style=flat-square)](https://github.com/GPUtw-ai/GPUtw-Skill/releases)

A portable Windows launcher for the official GPUtw MCP server. The Rust launcher starts the server when an MCP client connects and gives you one notification-area icon to see its status, stop it, and check upstream releases. The archive includes the official server and the Node.js runtime it uses.

## Quick start

1. Extract `GPUtw-MCP-windows-x64.zip` and keep the entire `GPUtw-MCP` folder together.
2. Open PowerShell in that folder and register the launcher with Codex.

   ```powershell
   codex mcp add gputw -- (Join-Path $PWD 'gputw-mcp.exe') --stdio
   codex mcp get gputw
   ```

3. Restart Codex and ask it to query the public GPU catalog with `list-gpus`. For another stdio MCP client, use the absolute path to `gputw-mcp.exe` as the command and `--stdio` as its argument.

Public catalog queries work without a key. For account tools, set `GPUTW_API_KEY` for this server in your MCP client configuration, then reopen the client. Only the launcher receives the key this way.

```powershell
codex mcp add gputw --env GPUTW_API_KEY=your-key -- (Join-Path $PWD 'gputw-mcp.exe') --stdio
```

The launcher also reads `GPUTW_API_KEY` from your Windows user environment. That stores the key as plain text in the registry and passes it to every program you start, so use it only when your client cannot set per-server environment variables.

## Security notes

- Keep the `GPUtw-MCP` folder somewhere only you can write to. Anyone who can change the folder can replace the launcher or the bundled Node.js.
- The launcher removes `NODE_OPTIONS`, `NODE_PATH`, `NODE_COMPILE_CACHE`, and `NODE_TLS_REJECT_UNAUTHORIZED` before it starts the official MCP. On networks with a custom certificate authority, use `NODE_EXTRA_CA_CERTS`.

## Notification area

| Status or action | Behavior |
| --- | --- |
| Amber indicator | The MCP server is starting. |
| Green indicator | The official server has responded to MCP initialization. |
| **關閉 GPUtw MCP** · Stop GPUtw MCP | Stops every local MCP session started by this package and removes the icon. Cloud GPU instances keep running. |
| **檢查官方更新** · Check upstream updates | Checks the official GitHub and npm versions immediately. |
| **官方發行紀錄** · Upstream release notes | Opens the GPUtw GitHub Releases page. |

Clients in the same Windows session share one icon. The last disconnect removes it. If the icon is hidden, expand the notification-area overflow on the taskbar.

## Architecture

```text
MCP client ── stdio ── Rust launcher ── stdio ── Official GPUtw MCP
                            └── Windows tray and update notifications
```

This repository maintains the Windows integration and packaging. GPUtw maintains the MCP tools and API behavior in its own repository. [upstream.json](upstream.json) pins the upstream GitHub release tag, MCP npm version, source commits, and integrity checks used for the bundle. GitHub publishes the Skill repository release and npm publishes the MCP server, so the version numbers can advance independently. [GPUtw MCP documentation](https://gputw.ai/zh-TW/docs/ai-assistant)

## Upstream updates

The launcher checks for stable releases in the background while MCP is connected, at most once per day per Windows user. It displays a notification for a newer GitHub release or MCP npm package. The packaged server remains in service until you build and deploy an updated archive.

To check both sources from the extracted folder, run the following command.

```powershell
& .\gputw-mcp.exe --check-updates | ConvertFrom-Json
```

### Update the bundled release

1. Review the [official GitHub release notes](https://github.com/GPUtw-ai/GPUtw-Skill/releases) and pick the exact tag and npm version to bundle. Preview that pair from the source checkout. The following example uses the existing `v1.3.0` and `1.2.0` pins.

   ```powershell
   .\update-upstream.ps1 -RepoTag v1.3.0 -McpVersion 1.2.0
   ```

2. Open the generated `candidate-upstream.json` and `bundle-imports.txt` in the printed preview folder. Review the source commits, standalone bundle imports, and embedded dependency notices before applying the candidate.

   ```powershell
   .\update-upstream.ps1 -ReviewedManifest 'path\to\candidate-upstream.json'
   .\package-windows.ps1 -VerifyUpstream
   ```

3. Rebuild, run the desktop integration test, and commit the pins and any required compatibility changes. Close active MCP sessions before replacing an installed bundle.

## Build and test

Use Windows x64, the Rust MSVC toolchain, the Windows SDK, PowerShell 7, and Windows `tar.exe`. The first build needs access to the pinned upstream downloads.

```powershell
.\package-windows.ps1
cargo test --locked --manifest-path tray/Cargo.toml
python -m unittest discover -s tests -v
```

The build produces `dist/GPUtw-MCP` and `dist/GPUtw-MCP-windows-x64.zip`. The desktop integration test needs Python 3.10+ and a Windows session with Explorer running. It checks MCP initialization, tray registration, multi-client shutdown, and reconnection.

## Contributing

Include the launcher version, the packaged `upstream.json`, Windows version, MCP client, and reproduction steps in bug reports. Remove API keys and account-specific data from any logs you share. For changes to stdio or the notification icon, run the desktop integration test before submitting.

## License and attribution

The distribution includes the licenses and notices for GPUtw MCP, Node.js, and bundled dependencies in `licenses/`. A license for the independently maintained Windows launcher has yet to be selected.
