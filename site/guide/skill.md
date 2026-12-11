# GPUtw Skill

The package includes the official GPUtw Skill at the release pinned in `upstream.json`. The Skill is GPUtw's knowledge pack that teaches an AI assistant how to use GPUtw. GPUtw MCP installs it into your project folders and keeps those copies up to date.

## Install from GPUtw MCP Manager {#install-from-gputw-mcp-manager}

Open the **Skill** tab of GPUtw MCP Manager and choose **Install in folder…**. Pick the project folder, then the AI tools that should get the Skill.

<figure class="doc-figure">

![GPUtw MCP Manager, Skill tab](/screenshots/en/manager-skill.png)

<figcaption>GPUtw MCP Manager, Skill tab</figcaption>
</figure>

The list shows each project folder with its AI tools, Skill version and status. **Update**, **Update all**, **Pin** / **Unpin** and **Open folder** act on the selected project.

| Status | Meaning |
| --- | --- |
| Up to date | The copy matches the packaged Skill. |
| Update available | The package has a newer Skill than the copy. |
| Local changes | Some files differ from what GPUtw MCP installed; updates keep them. |
| Pinned | `Update all` and `skill update --all` skip the project. |
| Newer than package | A newer package installed this copy; updates leave it alone. |

## Install from PowerShell {#install-from-powershell}

```powershell
.\gputw-mcp-cli.exe skill install C:\work\my-project
.\gputw-mcp-cli.exe skill status
.\gputw-mcp-cli.exe skill update --all
```

Use `--agent claude,codex,gemini` to choose the tools; all three are the default.

## Where the Skill goes {#where-the-skill-goes}

| AI tool | Location in the project |
| --- | --- |
| Claude Code | `.claude\skills\gputw\`, with `commands\gputw-*.md` also copied to `.claude\commands\` |
| Codex, Gemini CLI | `.agents\skills\gputw\` (one shared copy) |

Each copy has a `.gputw-skill.json` file that records what was installed, so you can commit the copy and teammates can update it the same way.

## Updates keep your changes {#updates-keep-your-changes}

An update replaces only files you have not changed:

- It keeps your local changes.
- It does not restore files you deleted.
- It never touches files you added.

`skill diff` shows your changes against the packaged version, and `--force <file>` or `--force-all` overwrites them. `skill pin` makes `skill update --all` skip a project.

::: tip Your own clone is safe
Folders without `.gputw-skill.json`, such as your own clone of the Skill, are never modified.
:::

## Newer than package {#newer-than-package}

To get a newer Skill, install a newer package. An older package never downgrades a copy that a newer package installed: the project shows as **Newer than package** and updates skip it, even with `--force-all`. To go back on purpose, run this on that one project:

```powershell
.\gputw-mcp-cli.exe skill update C:\work\my-project --downgrade
```
