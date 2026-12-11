# Quick start

GPUtw MCP for Windows is a portable launcher for the official GPUtw MCP server. When an MCP client connects, the Rust launcher starts the server and gives you one notification-area icon to see its status, stop it and check upstream releases. The archive includes the official server and the Node.js runtime it uses, so there is nothing else to install.

## Install {#install}

1. Download `GPUtw-MCP-windows-x64.zip` from the latest release on GitHub. The **Download** menu at the top of this site links to it.
2. Extract it and keep the entire `GPUtw-MCP` folder together. Put it somewhere only you can write to (see [Security notes](./security)).

::: warning Not from a temporary folder
If you run the launcher straight from the ZIP or from a temporary folder, GPUtw MCP Manager shows a warning and does not let you copy registration commands. Extract the whole folder to a permanent location first.
:::

## Register with your AI tool {#register-with-your-ai-tool}

Open PowerShell in the extracted folder and register the launcher with Codex:

```powershell
codex mcp add gputw -- (Join-Path $PWD 'gputw-mcp.exe') --stdio
codex mcp get gputw
```

Restart Codex and ask it to query the public GPU catalog with `list-gpus`.

For another stdio MCP client, use the absolute path to `gputw-mcp.exe` as the command and `--stdio` as its argument.

## Open GPUtw MCP Manager {#open-gputw-mcp-manager}

Double-click `gputw-mcp.exe` to open **GPUtw MCP Manager**. Its **Keys** tab holds your API keys and the connections that are using them; its **Skill** tab installs the GPUtw Skill into projects.

<figure class="doc-figure">

![GPUtw MCP Manager, Keys tab](/screenshots/en/manager-keys.png)

<figcaption>GPUtw MCP Manager, Keys tab</figcaption>
</figure>

The manager walks you through the first steps:

1. **Add a key**: click **Add key…** and paste a key you created on GPUtw.
2. **Connect to an AI tool**: click **Connect to AI tool…** and run the registration command in PowerShell.
3. **Try it**: reopen the AI tool and ask it to list your GPUtw instances.

Public catalog queries work without a key. Account tools need one: see [API keys](./api-keys).

## Next steps {#next-steps}

- [API keys](./api-keys): named keys, the default key and which key a connection uses.
- [GPUtw Skill](./skill): teach your AI assistant how to use GPUtw.
- [Notification area](./notification-area): what the icon and its menu show.
