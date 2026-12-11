# Security notes

- Keep the `GPUtw-MCP` folder somewhere only you can write to. Anyone who can change the folder can replace the launcher or the bundled Node.js.
- The launcher removes `NODE_OPTIONS`, `NODE_PATH`, `NODE_COMPILE_CACHE`, and `NODE_TLS_REJECT_UNAUTHORIZED` before it starts the official MCP. On networks with a custom certificate authority, use `NODE_EXTRA_CA_CERTS`.
- `gputw-mcp.exe` and `gputw-mcp-cli.exe` load run-time DLLs from System32 only. They refuse command-line arguments that contain an API key, and they show only the last four characters of a key.
- Skill installation writes only to `.claude\skills\gputw\`, `.claude\commands\gputw-*.md` and `.agents\skills\gputw\` inside the chosen project. It refuses symbolic links and junctions, and checks every packaged Skill file against the SHA-256 pinned in `upstream.json`.

## Where keys are kept {#where-keys-are-kept}

Named keys are stored in Windows Credential Manager for your Windows account, not in files. Registration commands name a key and never contain it.

The `GPUTW_API_KEY` user environment variable stores a key as plain text in the registry and passes it to every program you start. Import it as a named key instead (see [API keys](./api-keys#the-gputw-api-key-user-variable)).

## Reporting a problem {#reporting-a-problem}

Remove API keys and account-specific data from any logs you share. See [Build and test](../reference/build-and-test#contributing) for what to include in a bug report.
