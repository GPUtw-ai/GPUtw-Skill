[繁體中文](./README.md) ｜ English

# @gputw/mcp-server

Official [MCP](https://modelcontextprotocol.io) server for the **GPUtw** GPU cloud ([gputw.ai](https://gputw.ai)). From any MCP client: deploy and manage GPU instances, read live utilisation and logs, move models into `/vault`, rent overseas data-center GPUs, and (optionally) generate video and speech with the Sovereign Models API.

> **Stable `1.4.0`**. Ships as part of the [GPUtw Skill](https://github.com/GPUtw-ai/GPUtw-Skill), which also carries the integration guides the tools assume.

## Install

**Claude Code**: the plugin installs this server *and* the knowledge skill, and keeps the API key in secure storage.

```
/plugin marketplace add GPUtw-ai/GPUtw-Skill
/plugin install gputw@gputw
```

Or register the server on its own. The repo ships a pre-built single-file bundle, so a clone plus `node` is all it needs (no `npm install`):

```bash
git clone https://github.com/GPUtw-ai/GPUtw-Skill.git ~/.gputw-skill
claude mcp add gputw -s user -e GPUTW_API_KEY=gputw_live_xxx -- node ~/.gputw-skill/mcp/dist/stdio.mjs

# or from npm, no clone needed
claude mcp add gputw -s user -e GPUTW_API_KEY=gputw_live_xxx -- npx -y @gputw/mcp-server@latest
```

**Any other client** (Claude Desktop, Cursor, VS Code, Windsurf, Codex, Gemini CLI). From npm; for a clone, use `"command": "node"` with the absolute path to `mcp/dist/stdio.mjs`:

```json
{
  "mcpServers": {
    "gputw": {
      "command": "npx",
      "args": ["-y", "@gputw/mcp-server@latest"],
      "env": { "GPUTW_API_KEY": "gputw_live_xxx" }
    }
  }
}
```

Get a key from the GPUtw dashboard → **API Keys**. Use the narrowest preset that fits: `readonly` to look, `deploy` to launch, `operator` to stop/restart, **Upload token** (write-only `vault:write`) for CI uploads.

## Update

- **Claude Code plugin:** run `/plugin marketplace update gputw`, then `/plugin` → **Installed** → `gputw` → **Update now** (or `claude plugin update gputw@gputw` in a shell), then `/reload-plugins` or a new session. Plugins from GitHub marketplaces don't auto-update unless you turn it on under `/plugin` → **Marketplaces** → `gputw` → **Enable auto-update**.
- **Clone install:** `git -C ~/.gputw-skill pull`, then restart the client (in Claude Code, reconnect from `/mcp`).
- **npm (`npx -y @gputw/mcp-server@latest`):** restart the client. If it keeps starting an old version, pin it, e.g. `@gputw/mcp-server@1.4.0`, and bump it when you update.
- **Check the running version:** `serverInfo.version` in the initialize handshake. Release notes: [GitHub Releases](https://github.com/GPUtw-ai/GPUtw-Skill/releases).

## Environment

| Variable | Default | Purpose |
|---|---|---|
| `GPUTW_API_KEY` | — | Required for everything except the public catalogue |
| `GPUTW_API_BASE` | `https://api.gputw.ai/api` | Rarely changed |
| `GPUTW_TRANSFER_BASE` | `https://upload.gputw.ai` | Bulk-transfer host; falls back to the API host if absent |
| `GPUTW_MCP_ALLOW_EXEC` | unset | Set to `1` to expose `exec-in-instance` |
| `GPUTW_MODEL_KEY` | unset | Sovereign Models API key (`gtv_live_…` / `gtv_test_…`); enables the model tools |
| `GPUTW_MODEL_BASE` | `https://models.gputw.ai/v1` | Rarely changed |

## Tools

**26** by default; **7 more** with `GPUTW_MODEL_KEY`; `exec-in-instance` is opt-in.

- **Catalogue**: `list-gpus`, `list-available-nodes`, `list-templates`, `get-deploy-options`
- **Instances**: `create-instance` (optional `name`, `autoStopHours` / `autoStopAt`, `vaultSyncAck`; overseas with `catalogId` + `region`), `set-instance-auto-stop`, `rename-instance`, `stop-instance`, `delete-instance`, `delete-stopped-instances`, `restart-instance`, `restart-container`, `switch-instance-image`
- **Live state**: `list-instances`, `get-instance-status`, `get-instance-resources`, `get-instance-metrics`, `get-instance-logs`, `get-instance-events`
- **Vault**: `list-vault`, `get-vault-stats`, `upload-to-vault`, `download-model-to-vault`, `list-vault-downloads`
- **Overseas data centers**: `list-overseas-gpus`, `get-overseas-quote`
- **Sovereign Models API** (needs `GPUTW_MODEL_KEY`): `list-models`, `create-video`, `get-video`, `download-video`, `cancel-video`, `transcribe-audio`, `synthesize-speech`
- **Opt-in**: `exec-in-instance` (root shell; needs `GPUTW_MCP_ALLOW_EXEC=1` *and* the `instances:exec` scope)

Deploy order: `list-gpus` → `list-available-nodes` (with the `catalogId` from the first) → `list-templates` → `create-instance` (machine `id` as `nodeId`) → poll `get-instance-status` until `RUNNING`.

Not yet covered (use the REST API): ports and exposures, API-key management, billing, teams, notifications, reservations. For chat models, use any OpenAI SDK with base URL `https://models.gputw.ai/v1`.

## Notes worth knowing

- **Instances bill while `RUNNING`.** Always finish with `stop-instance` or `delete-instance`, and set `autoStopHours` on create as a safety net.
- **`stop-instance`, `delete-instance` and `switch-instance-image` erase `/workspace`**; `restart-container` keeps it by default. `/vault` is never touched.
- **`428 VAULT_SYNC_PENDING`**: nothing was created or charged. Ask the user whether to wait and resend, or resend with `vaultSyncAck: true` to start now.
- **Overseas instances** bill from machine allocation, delete `/workspace` on stop, and need paid balance.
- **Read `usage.source` on `get-instance-resources` first**: `none` means no telemetry and every metric is `null`, not idle. Judge OOM risk from `ramProgramBytes`.
- **Prefer `fastVault: true` machines** when a job loads large files from `/vault` on every start.
- **Model tools cost money**: `create-video`, `transcribe-audio` and `synthesize-speech` bill the GPUtw balance per use.
- **Responses are projected** to the decision-relevant fields, so the model's context is not wasted.
- **Errors are translated into actions**: which scope is missing, that the balance is short, that a machine was taken, or that a non-envelope response means the request never reached the API (usually a missing `User-Agent`).
- **Keys never leave the environment**: `gputw_live_…`, `gtv_live_…` and `gtv_test_…` strings are redacted from every reply.
