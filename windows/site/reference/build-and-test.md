# Build and test

Use Windows x64, the Rust MSVC toolchain, the Windows SDK, PowerShell 7, and Windows `tar.exe`. The first build needs access to the pinned upstream downloads.

```powershell
.\package-windows.ps1
cargo test --locked --manifest-path tray/Cargo.toml
python -m unittest discover -s tests -v
```

The build produces `dist/GPUtw-MCP`, which contains `gputw-mcp.exe` and `gputw-mcp-cli.exe`, and `dist/GPUtw-MCP-windows-x64.zip`.

## Desktop integration test {#desktop-integration-test}

The desktop integration test needs Python 3.10+ and an interactive Windows session with Explorer running. It checks MCP initialization, tray registration, multi-client shutdown, reconnection, and named keys in an isolated test group. It also installs, changes and updates the Skill in a temporary project.

## This documentation {#this-documentation}

The site lives in `site/` and is built with VitePress. Building it also writes a Markdown and a PDF file for every page and for the whole documentation, in every language.

```powershell
cd site
npm ci
npx playwright install chromium
npm run build
```

`site/scripts/capture-screenshots.py` takes the screenshots of the app in English and Traditional Chinese, using demo data in an isolated test group.

## Contributing {#contributing}

Include the launcher version, the packaged `upstream.json`, Windows version, MCP client, and reproduction steps in bug reports. Remove API keys and account-specific data from any logs you share. For changes to stdio or the notification icon, run the desktop integration test before submitting.

## License and attribution {#license-and-attribution}

The distribution includes the licenses and notices for GPUtw MCP, Node.js, and bundled dependencies in `licenses/`. The Windows launcher itself is released under the [MIT License](https://github.com/CXPhoenix/gputw-mcp-windows/blob/main/LICENSE).
