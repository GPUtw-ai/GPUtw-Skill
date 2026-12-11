# Upstream updates

The launcher checks for stable releases in the background while MCP is connected, at most once per day per Windows user. It displays a notification for a newer GitHub release or MCP npm package. The packaged server remains in service until you build and deploy an updated archive.

To check both sources from the extracted folder, run:

```powershell
& .\gputw-mcp.exe --check-updates | ConvertFrom-Json
```

The notification-area menu also has **Check upstream updates** and **Upstream release notes**.

## Update the bundled release {#update-the-bundled-release}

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
