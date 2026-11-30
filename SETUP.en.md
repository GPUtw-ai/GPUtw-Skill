[繁體中文](./SETUP.md) ｜ English

# Setup: Claude Code, Codex CLI, Gemini CLI, Cursor, GitHub Copilot, Claude.ai

For Claude Code the plugin is recommended (see the [README](./README.en.md#install-claude-code-plugin)). The other ways to install are below; Codex, Gemini and similar tools use `AGENTS.md` / `GEMINI.md` / a project instruction file as the entry point.

## Claude Code (manual skill install)

```bash
# Personal, shared by every project
git clone https://github.com/GPUtw-ai/GPUtw-Skill.git ~/.claude/skills/gputw
# or per project
git clone https://github.com/GPUtw-ai/GPUtw-Skill.git .claude/skills/gputw
```

(Optional) slash commands: `cp ~/.claude/skills/gputw/commands/gputw-*.md ~/.claude/commands/` adds `/gputw-deploy`, `/gputw-monitor`, `/gputw-vault` and `/gputw-debug`. The plugin already includes them.

> ⚠️ Pick either the plugin or a manual install. They share a name, and Claude Code uses the plugin and skips the manual copy.

## Claude.ai / Claude API (skill upload)

Zip this folder and upload it under Settings → Features → Skills. The `SKILL.md` frontmatter uses only the fields the spec allows. To update, download the zip again and re-upload; it applies to new conversations.

## OpenAI Codex CLI

```bash
npm install -g @openai/codex

# Per project (recommended)
git clone https://github.com/GPUtw-ai/GPUtw-Skill.git .gputw-skill
# or global
git clone https://github.com/GPUtw-ai/GPUtw-Skill.git ~/.codex/gputw-skill
# or as a submodule
git submodule add https://github.com/GPUtw-ai/GPUtw-Skill.git .gputw-skill
```

Add to the `AGENTS.md` at your project root:

```markdown
## GPUtw Skill
For anything about GPUtw / gputw.ai / `/vault` / `gputw_live_`, read `.gputw-skill/AGENTS.md` (entry point) and `.gputw-skill/SKILL.md` (full knowledge base).
Guides are in `.gputw-skill/guides/`, the endpoint list in `.gputw-skill/references/endpoints.md`, and official doc URLs in `.gputw-skill/references/docs-site.md`.
```

Codex also supports a native skills folder: put the whole folder at `.agents/skills/gputw/` (project) or `~/.agents/skills/gputw/` (user) and call it with `$gputw`.

Check: `codex "What prefix does a GPUtw API key have?"` → `gputw_live_`.

## Google Gemini CLI

```bash
npm install -g @google/gemini-cli
git clone https://github.com/GPUtw-ai/GPUtw-Skill.git .gputw-skill      # or ~/.gemini/gputw-skill
```

Add to your project's `GEMINI.md`:

```markdown
## GPUtw Skill
For anything about GPUtw, read `.gputw-skill/GEMINI.md` (entry point) and `.gputw-skill/SKILL.md`.
```

Check: `gemini "What prefix does a GPUtw API key have?"` → `gputw_live_`.

## Cursor

```bash
git clone https://github.com/GPUtw-ai/GPUtw-Skill.git .gputw-skill
```

Add the same block as for Codex to the project's `AGENTS.md` (or Cursor Rules). Cursor reads `.gputw-skill/SKILL.md` on its own; use `@web` for official doc pages.

## GitHub Copilot (VS Code Copilot Chat / Copilot CLI / Visual Studio)

```bash
git clone https://github.com/GPUtw-ai/GPUtw-Skill.git .gputw-skill
```

Create `.github/copilot-instructions.md` at the project root:

```markdown
# GPUtw Skill: Copilot custom instructions

This project uses the GPUtw Skill (`.gputw-skill/`) as its knowledge base for the GPUtw API.

## How to use it
For questions about GPUtw / gputw.ai / `/vault` / `gputw_live_`:
1. Read `.gputw-skill/SKILL.md` first (decision tree, rules, quick reference)
2. Follow the decision tree into `.gputw-skill/guides/NN-*.md`
3. Check `.gputw-skill/references/endpoints.md` before citing an endpoint; use #fetch on the official pages in `.gputw-skill/references/docs-site.md` for field details
4. Base runnable examples on `.gputw-skill/scripts/gputw_client.py`

## Fixed facts
- API base `https://api.gputw.ai/api`; key `Authorization: Bearer gputw_live_…`; send a `User-Agent` on every request
- Response envelope `{ "success", "data", "error" }`
- Every workflow ends with `POST /instances/stop` or `/delete`
```

## Pin a version

```bash
cd .gputw-skill && git tag -l && git checkout v1.4.0
```

## Update

| Installed as | Update command |
|---|---|
| `git clone` into `.gputw-skill`, `~/.codex/gputw-skill`, `~/.gemini/gputw-skill` or `.agents/skills/gputw` | `git -C <folder> pull` |
| `git submodule` | `git submodule update --remote .gputw-skill`, then commit the new submodule pointer |
| Pinned to a tag | `git -C <folder> fetch --tags && git -C <folder> checkout <new tag>` |

Start a new CLI session afterwards so the assistant re-reads `AGENTS.md` / `GEMINI.md`. Clients with the MCP server attached need a restart to pick up the new server (it runs from `mcp/dist/stdio.mjs` in the same folder). The project-level `AGENTS.md` / `GEMINI.md` point at files inside the folder, so they need no change.

## Sovereign Models API key (optional)

To let the assistant or the MCP server call the Sovereign Models API (video, speech), create a `gtv_live_` key in the dashboard → API & Models → Sovereign Models and set it as `GPUTW_MODEL_KEY`. It is a different key from `GPUTW_API_KEY` (`gputw_live_`).

## Other frameworks

Any agent that understands the [Agent Skills](https://agentskills.io) format (`SKILL.md` + `references/` + `scripts/`): drop this folder into its skills directory.
