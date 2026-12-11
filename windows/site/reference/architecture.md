# Architecture

```text
MCP client ── stdio ── Rust launcher ── stdio ── Official GPUtw MCP
                            └── Windows tray and update notifications
```

The MCP client starts `gputw-mcp.exe --stdio`. The Rust launcher resolves the API key for the connection, starts the official GPUtw MCP server on the bundled Node.js runtime, and passes MCP messages between the two over stdio. The same launcher owns the notification-area icon for every client in the Windows session.

## What this repository maintains {#what-this-repository-maintains}

This repository maintains the Windows integration and packaging. GPUtw maintains the MCP tools and API behavior in its own repository.

[`upstream.json`](https://github.com/CXPhoenix/gputw-mcp-windows/blob/main/upstream.json) pins the upstream GitHub release tag, MCP npm version, source commits, and integrity checks used for the bundle. GitHub publishes the Skill repository release and npm publishes the MCP server, so the version numbers can advance independently.

See the [GPUtw MCP documentation](https://gputw.ai/zh-TW/docs/ai-assistant) for the MCP tools themselves.

## The package {#the-package}

The build produces `dist/GPUtw-MCP`, which contains `gputw-mcp.exe` and `gputw-mcp-cli.exe`, and `dist/GPUtw-MCP-windows-x64.zip`. The package also contains:

- the official GPUtw MCP server and the Node.js runtime it uses,
- `skill\`, the Skill files pinned in `upstream.json`,
- `licenses\`, the licenses and notices for GPUtw MCP, Node.js, and bundled dependencies.
