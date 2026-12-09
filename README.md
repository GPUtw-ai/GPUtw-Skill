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

### API keys

Public catalog queries work without a key. For account tools, save your GPUtw API key as a named key. Double-click `gputw-mcp.exe` to open **GPUtw MCP Manager**, choose **Add key…**, then use **Connect to AI tool…** to copy a registration command. The command names the key and never contains it. From PowerShell, use `gputw-mcp-cli.exe` instead.

```powershell
.\gputw-mcp-cli.exe key add school --default
codex mcp add gputw '--' (Join-Path $PWD 'gputw-mcp.exe') --stdio --key school
```

Named keys are stored in Windows Credential Manager for your Windows account. Each connection uses the first of these that exists: the key named by `--key` (the connection refuses to start if that key is missing), `GPUTW_API_KEY` set for this server in the MCP client, the default key, and the `GPUTW_API_KEY` user environment variable. Run `.\gputw-mcp-cli.exe key resolve` to see which one applies. If an AI tool starts the launcher in a sandbox that cannot read Credential Manager, set `GPUTW_API_KEY` for this server in the client instead. A sandbox may run as a different Windows account, so do not run `gputw-mcp-cli.exe key add` inside it; the key would be saved to that account.

The `GPUTW_API_KEY` user environment variable stores the key as plain text in the registry and passes it to every program you start. The manager window offers to import it as a named key.

Run `.\gputw-mcp-cli.exe` with no arguments to list every command. Add `--json` for machine-readable output.

### GPUtw Skill

The package includes the official GPUtw Skill at the release pinned in `upstream.json`, which teaches AI assistants how to use GPUtw. Install it into a project from the **Skill** tab of GPUtw MCP Manager with **Install in folder…**, or from PowerShell:

```powershell
.\gputw-mcp-cli.exe skill install C:\work\my-project
.\gputw-mcp-cli.exe skill status
.\gputw-mcp-cli.exe skill update --all
```

| AI tool | Location in the project |
| --- | --- |
| Claude Code | `.claude\skills\gputw\`, with `commands\gputw-*.md` also copied to `.claude\commands\` |
| Codex, Gemini CLI | `.agents\skills\gputw\` (one shared copy) |

Use `--agent claude,codex,gemini` to choose the tools; all three are the default. Each copy has a `.gputw-skill.json` file that records what was installed, so you can commit the copy and teammates can update it the same way. An update replaces only files you have not changed: it keeps your local changes, does not restore files you deleted, and never touches files you added. `skill diff` shows your changes against the packaged version, and `--force <file>` or `--force-all` overwrites them. `skill pin` makes `skill update --all` skip a project. Folders without `.gputw-skill.json`, such as your own clone of the Skill, are never modified. To get a newer Skill, install a newer package. An older package never downgrades a copy that a newer package installed: the project shows as *Newer than package* and updates skip it, even with `--force-all`. To go back on purpose, run `skill update <project-folder> --downgrade` on that one project.

## Security notes

- Keep the `GPUtw-MCP` folder somewhere only you can write to. Anyone who can change the folder can replace the launcher or the bundled Node.js.
- The launcher removes `NODE_OPTIONS`, `NODE_PATH`, `NODE_COMPILE_CACHE`, and `NODE_TLS_REJECT_UNAUTHORIZED` before it starts the official MCP. On networks with a custom certificate authority, use `NODE_EXTRA_CA_CERTS`.
- `gputw-mcp.exe` and `gputw-mcp-cli.exe` load run-time DLLs from System32 only. They refuse command-line arguments that contain an API key, and they show only the last four characters of a key.
- Skill installation writes only to `.claude\skills\gputw\`, `.claude\commands\gputw-*.md` and `.agents\skills\gputw\` inside the chosen project. It refuses symbolic links and junctions, and checks every packaged Skill file against the SHA-256 pinned in `upstream.json`.

## Notification area

| Status or action | Behavior |
| --- | --- |
| Amber indicator | The MCP server is starting. |
| Green indicator | The official server has responded to MCP initialization. |
| **Key: …** | Names the key this connection uses, and flags it when GPUtw rejects it or its expiry date is near. |
| **Manage…** | Opens GPUtw MCP Manager. |
| **Platform status: …** | Shows whether the GPUtw platform is operational, degraded, or disrupted. Opens the status page. |
| **Platform announcements (N)** | Lists active GPUtw platform announcements. Each one opens the status page. |
| **Stop GPUtw MCP** | Stops every local MCP session started by this package and removes the icon. Cloud GPU instances keep running. |
| **Check upstream updates** | Checks the official GitHub and npm versions immediately. |
| **Upstream release notes** | Opens the GPUtw GitHub Releases page. |

Menus and notifications use Traditional Chinese when the Windows display language is Traditional Chinese, and English otherwise. Notifications also report a named key that is missing or rejected, and remind you 14 days before, 3 days before, and on a key's expiry date.

The process that owns the icon reads the GPUtw platform status and announcements from `api.gputw.ai` when it takes the icon and every 10 minutes after that. It sends no key and follows no redirects. New important announcements, a worse platform status, and a return to normal operation are shown in a notification (several at once are combined into one); other announcements only appear in the menu. Clicking a notification or a menu item opens the status page in Traditional Chinese, Japanese, or English, following the Windows display language.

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

The build produces `dist/GPUtw-MCP`, which contains `gputw-mcp.exe` and `gputw-mcp-cli.exe`, and `dist/GPUtw-MCP-windows-x64.zip`. The desktop integration test needs Python 3.10+ and an interactive Windows session with Explorer running. It checks MCP initialization, tray registration, multi-client shutdown, reconnection, and named keys in an isolated test group.

The package also contains `skill\`, the Skill files pinned in `upstream.json`. The integration test also installs, changes and updates the Skill in a temporary project.

## Contributing

Include the launcher version, the packaged `upstream.json`, Windows version, MCP client, and reproduction steps in bug reports. Remove API keys and account-specific data from any logs you share. For changes to stdio or the notification icon, run the desktop integration test before submitting.

## License and attribution

The distribution includes the licenses and notices for GPUtw MCP, Node.js, and bundled dependencies in `licenses/`. A license for the independently maintained Windows launcher has yet to be selected.
