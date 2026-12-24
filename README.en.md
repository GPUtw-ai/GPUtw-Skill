[繁體中文](./README.md) ｜ English

# GPUtw Skill: rent GPUs in Taiwan from your AI coding agent

> **V1.4.2** ｜ Official Agent Skill and MCP server for [GPUtw](https://gputw.ai/en?utm_source=github&utm_medium=readme&utm_campaign=launch) ｜ MIT licensed

Tell Claude Code, Codex CLI, Cursor, GitHub Copilot or Gemini CLI what you want in plain language, and it will open a GPU on GPUtw, wait until it is `RUNNING`, run your work, move models into persistent storage (`/vault`), and remember to shut it down. It can also call the GPUtw Sovereign Models API (chat, MiniMax H3 video, Taiwanese Mandarin speech) or rent GPUs in overseas data centers.

## Examples

> Open an RTX 4090 on GPUtw with the PyTorch template, give me the SSH command once it is RUNNING, and always stop it at the end.

> Download the FLUX VAE from Hugging Face into my Vault, where ComfyUI can see it.

> Generate a 5-second 768p video of a night market with MiniMax H3 and download it to my computer.

## Install (Claude Code plugin)

```
/plugin marketplace add GPUtw-ai/GPUtw-Skill
/plugin install gputw@gputw
```

The installer asks for your GPUtw API key (create one in the dashboard → API Keys; it starts with `gputw_live_`) and, optionally, a Sovereign Models key (`gtv_live_`). Keys are kept in secure storage, never in plain config.

## MCP server only

```bash
claude mcp add gputw -s user -e GPUTW_API_KEY=gputw_live_xxx -- npx -y @gputw/mcp-server@latest
```

26 tools by default; add `-e GPUTW_MODEL_KEY=gtv_live_xxx` for 7 more Sovereign Models tools (video, speech). See [`mcp/README.en.md`](./mcp/README.en.md) and [`guides/12-mcp.md`](./guides/12-mcp.md).

## Other tools

Codex CLI, Gemini CLI, Cursor, GitHub Copilot, Claude.ai upload: see [`SETUP.en.md`](./SETUP.en.md).

## Windows launcher

[`windows/`](./windows/README.md): a portable Windows launcher for the MCP server (Rust) that bundles the official server and Node.js. Its notification-area icon shows the status, stops the server, manages API keys (kept in Windows Credential Manager) and installs the Skill. Full guide: <https://cxphoenix.github.io/gputw-mcp-windows/>

## Update

| Installed via | Update |
|---|---|
| Claude Code plugin | `/plugin marketplace update gputw`, then `/plugin` → **Installed** → `gputw` → **Update now**, then `/reload-plugins` |
| Manual clone | `git -C <folder> pull`, then start a new session |
| npm (`npx … @latest`) | Restart the client; to pin a version use `@gputw/mcp-server@1.4.2` |

Plugins do not auto-update by default; turn it on under `/plugin` → **Marketplaces** → `gputw` → **Enable auto-update**. Release notes: [`CHANGELOG.md`](./CHANGELOG.md) (Traditional Chinese).

## What it covers

| Topic | Contents |
|---|---|
| Deploying | GPU catalogue, available machines, fast-vault machines, templates and custom images, auto-stop, instance names, linked DGX groups |
| Monitoring and debugging | Status polling, usage (memory, network), events, logs, running commands in the container, error-code reference |
| Vault | Uploads (including resumable chunked uploads), Hugging Face / URL downloads, team vaults, folder sync, conflict copies |
| Overseas data centers | Offers, quotes, creating, and how they differ from Taiwan machines |
| Sovereign Models API | Gemma 4 and MedGemma chat, MiniMax H3 video, Breeze ASR 25 speech-to-text, BreezyVoice text-to-speech |
| Billing | Credit rules, credit types, teams, service status |

The knowledge base is written in Traditional Chinese, but the assistant always answers in **your** language; API fields, endpoints and code stay untranslated.

## Check it works

Ask the assistant: "What prefix does a GPUtw API key have?" The answer **`gputw_live_`** means the skill is loaded.

## Security and privacy

- This package contains only the public API contract and GPUtw's official documentation.
- The assistant is told to read keys only from environment variables, send them only in the `Authorization` header, and never log them; `instances:exec` goes only to dedicated keys.
- Since MCP server 1.4.1, every id argument is checked against a strict pattern (instance ids must be UUIDs) and every API path segment is percent-encoded, with `.` / `..` refused. Older versions could be steered to other API endpoints by a crafted id such as `../other-route?x=` (CWE-22); update to 1.4.1 or later (1.4.2 is current; npm installs use `npx -y @gputw/mcp-server@latest`, and pinned installs should move to `@1.4.2`).
- Report problems in GitHub Issues, and **never paste an API key into an issue**.

## Docs

- GPUtw documentation: <https://gputw.ai/en/docs>
- Sovereign Models API: <https://gputw.ai/en/docs/model-api>
- Service status: <https://gputw.ai/en/status>

## Acknowledgements

- **CXPh03n1x (FHSH)** built the Windows MCP launcher ([`windows/`](./windows/README.md), original project [CXPhoenix/gputw-mcp-windows](https://github.com/CXPhoenix/gputw-mcp-windows)): the tray app, the key manager and four-language documentation. Thank you for what you have given the GPUtw community!

## License

[MIT](./LICENSE) © 2026 GPUtw.ai
