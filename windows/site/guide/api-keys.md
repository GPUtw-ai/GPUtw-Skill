# API keys

Public catalog queries work without a key. For account tools, save your GPUtw API key as a **named key**. Named keys let different MCP clients use different accounts or scopes, and a rotated key can replace the old one under the same name.

## Add a key in GPUtw MCP Manager {#add-a-key-in-gputw-mcp-manager}

Double-click `gputw-mcp.exe` to open **GPUtw MCP Manager** and choose **Add key…**. Paste the key; it is not shown on screen. You can give it an expiry date, make it the default key, and clear the clipboard after saving.

<figure class="doc-figure">

![The Add key dialog](/screenshots/en/dialog-add-key.png)

<figcaption>Add key</figcaption>
</figure>

When you save, the key is checked against GPUtw. If GPUtw rejects it (HTTP 401), you can go back and fix it or save it anyway. If GPUtw cannot be reached, the key is saved as *Not checked*.

The **Keys** tab lists every named key with its default mark, expiry date, status, the last four characters of the key, and whether a connection is using it. **Replace key…**, **Rename…**, **Set as default**, **Remove…** and **Check status** act on the selected key. **Active connections** shows which key each live connection uses.

<figure class="doc-figure">

![GPUtw MCP Manager, Keys tab with three named keys](/screenshots/en/manager-keys.png)

<figcaption>Named keys and active connections</figcaption>
</figure>

## Connect an AI tool {#connect-an-ai-tool}

Choose **Connect to AI tool…** to copy a registration command for Codex (PowerShell) or a JSON configuration. Pick a named key, or the default key (no `--key`). The command names the key and never contains it.

<figure class="doc-figure">

![The Connect to AI tool dialog](/screenshots/en/dialog-connect.png)

<figcaption>Connect to AI tool</figcaption>
</figure>

## Use the command line {#use-the-command-line}

From PowerShell, use `gputw-mcp-cli.exe` instead:

```powershell
.\gputw-mcp-cli.exe key add school --default
codex mcp add gputw '--' (Join-Path $PWD 'gputw-mcp.exe') --stdio --key school
```

`key add` asks for the key without echoing it. See [Command line](../reference/cli) for every command.

## Which key a connection uses {#which-key-a-connection-uses}

Named keys are stored in Windows Credential Manager for your Windows account. Each connection uses the first of these that exists:

1. The key named by `--key`. The connection refuses to start if that key is missing.
2. `GPUTW_API_KEY` set for this server in the MCP client.
3. The default key.
4. The `GPUTW_API_KEY` user environment variable.

With none of them, the connection can only query the public catalog. Run this to see which one applies:

```powershell
.\gputw-mcp-cli.exe key resolve
```

::: warning AI tools in a sandbox
If an AI tool starts the launcher in a sandbox that cannot read Credential Manager, set `GPUTW_API_KEY` for this server in the client instead. A sandbox may run as a different Windows account, so do not run `gputw-mcp-cli.exe key add` inside it; the key would be saved to that account.
:::

## Expiry dates and status {#expiry-dates-and-status}

A key may have an expiry date, the date after which GPUtw stops accepting it. Notifications remind you 14 days before, 3 days before, and on a key's expiry date. Notifications also report a named key that is missing or rejected.

| Status | Meaning |
| --- | --- |
| Valid | GPUtw accepts the key. |
| Rejected | GPUtw currently refuses the key (HTTP 401). It may have expired or been revoked, or the platform may be failing. |
| Missing permission | The key works but lacks a scope (HTTP 403). |
| Past expiry date | The key's expiry date has passed. |
| Expires in N days / Expires today | The expiry date is near. |
| Not checked | The key has not been checked yet, for example because GPUtw could not be reached. |

*Rejected* is not the same as *Past expiry date*: GPUtw does not say why it refuses a key.

## The GPUTW_API_KEY user variable {#the-gputw-api-key-user-variable}

The `GPUTW_API_KEY` user environment variable stores the key as plain text in the registry and passes it to every program you start. When it is set, the manager window offers to import it as a named key, and then to delete the variable. From the command line, use `key import-env`.

## Removing a key {#removing-a-key}

Removing a key deletes it from this computer only; it stays valid on GPUtw. Revoke it on GPUtw to disable it. If you rename a key, change MCP clients registered with `--key <old-name>` to the new name, otherwise their next connection is refused.
