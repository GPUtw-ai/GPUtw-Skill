# Command line

The package has two programs:

- `gputw-mcp.exe` serves MCP to clients and opens GPUtw MCP Manager.
- `gputw-mcp-cli.exe` is the console tool for keys and the Skill.

Run them from the extracted `GPUtw-MCP` folder.

## gputw-mcp.exe {#gputw-mcp-exe}

```text
gputw-mcp.exe --stdio [--key <name>] | --keys | --version | --check-updates
```

| Usage | What it does |
| --- | --- |
| `--stdio` | Serves MCP over stdio. Use this as the command in your MCP client. |
| `--stdio --key <name>` | Same, with the named key `<name>`. The connection refuses to start if that key is missing. |
| no arguments, or `--keys` | Opens GPUtw MCP Manager. |
| `--version` | Prints the version. |
| `--check-updates` | Checks the official GitHub and npm versions and prints JSON. |

Never pass an API key itself as an argument: both programs refuse it.

## gputw-mcp-cli.exe {#gputw-mcp-cli-exe}

Run `.\gputw-mcp-cli.exe` with no arguments to list every command. Add `--json` for machine-readable output.

```text
gputw-mcp-cli [--json] <command>

  key list [--check]
  key add <name> [--expires <yyyy-mm-dd>|never] [--default] [--stdin] [--no-check]
  key rotate <name> [--expires <yyyy-mm-dd>|never] [--default] [--stdin] [--no-check]
  key rename <old-name> <new-name>
  key remove <name> [--yes]
  key default [<name>|--clear]
  key check [<name>|--all]
  key expires <name> <yyyy-mm-dd>|never
  key command [<name>] [--client codex|json]
  key resolve [--key <name>]
  key import-env [--name <name>] [--remove-env] [--no-check]
  skill install <project-folder> [--agent claude,codex,gemini]
  skill update <project-folder> [--force <file>]… [--force-all] [--downgrade]
  skill update --all [--force-all]
  skill status [<project-folder>]
  skill diff <project-folder> [<file>]
  skill pin <project-folder>
  skill unpin <project-folder>
  skill list
  connections
  --version
```

### Keys {#keys}

| Command | What it does |
| --- | --- |
| `key list [--check]` | Lists named keys: name, default, expiry date, status, key ending and whether a connection uses it. |
| `key add <name>` | Saves a new named key. It asks for the key without echoing it; `--stdin` reads it from standard input. The key is checked against GPUtw unless you add `--no-check`; a rejected key is not saved. |
| `key rotate <name>` | Replaces the key under an existing name. Its expiry date and check history are reset. |
| `key rename <old-name> <new-name>` | Renames a key. Change MCP clients registered with `--key <old-name>`. |
| `key remove <name> [--yes]` | Removes the key from this computer. It stays valid on GPUtw. Without an interactive console, `--yes` is required. |
| `key default [<name>\|--clear]` | Shows, sets or clears the default key. |
| `key check [<name>\|--all]` | Checks keys against GPUtw. |
| `key expires <name> <yyyy-mm-dd>\|never` | Sets or clears a key's expiry date. |
| `key command [<name>] [--client codex\|json]` | Prints a registration command for Codex, or a JSON configuration. It names the key and never contains it. |
| `key resolve [--key <name>]` | Shows which key `--stdio` would use, and where it comes from. |
| `key import-env` | Imports the `GPUTW_API_KEY` user environment variable as a named key. `--remove-env` deletes the variable afterwards. |

Key names use lowercase letters, digits, underscores and hyphens, start with a letter or digit, and have at most 32 characters.

### Skill {#skill}

| Command | What it does |
| --- | --- |
| `skill install <project-folder>` | Installs the packaged Skill. `--agent` chooses among `claude`, `codex` and `gemini`; all three are the default. |
| `skill update <project-folder>` | Updates one project. Local changes are kept unless you add `--force <file>` or `--force-all`. `--downgrade` takes a *Newer than package* copy back to this package's Skill. |
| `skill update --all` | Updates every project that is not pinned. Only `--force-all` can be combined with `--all`. |
| `skill status [<project-folder>]` | Shows project folder, AI tools, version and status. |
| `skill diff <project-folder> [<file>]` | Shows local changes against the packaged version. |
| `skill pin` / `skill unpin` | Makes `skill update --all` skip a project, or stop skipping it. |
| `skill list` | Lists the projects that have the Skill. |

### Connections {#connections}

`connections` lists the active connections: process ID, client, key, where the key came from, and when the connection started.
