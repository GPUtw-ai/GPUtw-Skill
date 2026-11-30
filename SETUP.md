繁體中文 ｜ [English](./SETUP.en.md)

# 安裝指南：Claude Code、Codex CLI、Gemini CLI、Cursor、GitHub Copilot、Claude.ai

Claude Code 建議用外掛安裝（見 [README](./README.md#安裝claude-code-外掛)）。以下是其他安裝方式；Codex、Gemini 等平台以 `AGENTS.md` / `GEMINI.md` / 專案指令檔作為入口。

## Claude Code（手動安裝 Skill）

```bash
# 個人全域（所有專案共用）
git clone https://github.com/GPUtw-ai/GPUtw-Skill.git ~/.claude/skills/gputw
# 或專案層級
git clone https://github.com/GPUtw-ai/GPUtw-Skill.git .claude/skills/gputw
```

（選用）斜線指令：`cp ~/.claude/skills/gputw/commands/gputw-*.md ~/.claude/commands/`，提供 `/gputw-deploy`、`/gputw-monitor`、`/gputw-vault`、`/gputw-debug`。用外掛安裝時已包含，不需另外複製。

> ⚠️ 外掛與手動安裝請只選一種：兩者同名，Claude Code 會以外掛為準、略過手動那份。

## Claude.ai / Claude API（上傳 Skill）

把本資料夾壓縮成 zip，在 Settings → Features → Skills 上傳。`SKILL.md` 的 frontmatter 只用規範允許的欄位，可直接上傳。更新時重新下載 zip 再上傳，於新對話生效。

## OpenAI Codex CLI

```bash
npm install -g @openai/codex

# 專案層級（建議）
git clone https://github.com/GPUtw-ai/GPUtw-Skill.git .gputw-skill
# 或全域
git clone https://github.com/GPUtw-ai/GPUtw-Skill.git ~/.codex/gputw-skill
# 或 submodule
git submodule add https://github.com/GPUtw-ai/GPUtw-Skill.git .gputw-skill
```

在專案根目錄的 `AGENTS.md` 加入：

```markdown
## GPUtw Skill
遇到 GPUtw / gputw.ai / `/vault` / `gputw_live_` 相關需求時，讀取 `.gputw-skill/AGENTS.md`（入口）與 `.gputw-skill/SKILL.md`（完整知識庫）。
指南在 `.gputw-skill/guides/`，端點清單在 `.gputw-skill/references/endpoints.md`，官方文件 URL 在 `.gputw-skill/references/docs-site.md`。
```

Codex 也支援原生 skills 目錄：把整個資料夾放到 `.agents/skills/gputw/`（專案）或 `~/.agents/skills/gputw/`（使用者），即可用 `$gputw` 明確呼叫。

驗證：`codex "GPUtw API key 的前綴是什麼？"` → 回答 `gputw_live_`。

## Google Gemini CLI

```bash
npm install -g @google/gemini-cli
git clone https://github.com/GPUtw-ai/GPUtw-Skill.git .gputw-skill      # 或 ~/.gemini/gputw-skill
```

在專案 `GEMINI.md` 加入：

```markdown
## GPUtw Skill
遇到 GPUtw 相關需求時，讀取 `.gputw-skill/GEMINI.md`（入口）與 `.gputw-skill/SKILL.md`。
```

驗證：`gemini "GPUtw API key 的前綴是什麼？"` → `gputw_live_`。

## Cursor

```bash
git clone https://github.com/GPUtw-ai/GPUtw-Skill.git .gputw-skill
```

在專案 `AGENTS.md`（或 Cursor Rules）加入與 Codex 相同的指引區塊。Cursor 會自動讀取 `.gputw-skill/SKILL.md`；查官方頁面時使用 `@web`。

## GitHub Copilot（VS Code Copilot Chat / Copilot CLI / Visual Studio）

```bash
git clone https://github.com/GPUtw-ai/GPUtw-Skill.git .gputw-skill
```

建立專案根目錄的 `.github/copilot-instructions.md`：

```markdown
# GPUtw Skill — Copilot 自訂指令

本專案使用 GPUtw Skill 作為 GPUtw API 的整合知識庫（`.gputw-skill/`）。

## 使用方式
遇到 GPUtw / gputw.ai / `/vault` / `gputw_live_` 相關問題時：
1. 先讀 `.gputw-skill/SKILL.md`（決策樹、注意事項、快速參考）
2. 依決策樹讀對應的 `.gputw-skill/guides/NN-*.md`
3. 引用端點前查 `.gputw-skill/references/endpoints.md`；欄位細節用 #fetch 讀 `.gputw-skill/references/docs-site.md` 內的官方頁面
4. 可執行範例以 `.gputw-skill/scripts/gputw_client.py` 為基底

## 固定事實
- API base `https://api.gputw.ai/api`；金鑰 `Authorization: Bearer gputw_live_…`；每個請求帶 `User-Agent`
- 回應信封 `{ "success", "data", "error" }`
- 流程結尾必定 `POST /instances/stop` 或 `/delete`
```

## 版本固定

```bash
cd .gputw-skill && git tag -l && git checkout v1.4.0
```

## 更新

| 安裝方式 | 更新指令 |
|---|---|
| `git clone` 到 `.gputw-skill`、`~/.codex/gputw-skill`、`~/.gemini/gputw-skill` 或 `.agents/skills/gputw` | `git -C <資料夾> pull` |
| `git submodule` | `git submodule update --remote .gputw-skill`，然後 commit 新的 submodule 指標 |
| 釘在某個 tag | `git -C <資料夾> fetch --tags && git -C <資料夾> checkout <新版 tag>` |

更新後開新的 CLI session，讓助理重新讀取 `AGENTS.md` / `GEMINI.md`。有接 MCP 伺服器的客戶端要重啟，伺服器才會換成新版（它直接從同一個資料夾的 `mcp/dist/stdio.mjs` 啟動）。專案層的 `AGENTS.md` / `GEMINI.md` 指向的是資料夾內的檔案，更新時不用改。

## 主權模型 API 金鑰（選用）

要讓助理或 MCP 伺服器呼叫主權模型 API（影片、語音），在控制台 → API 與模型 → 主權模型建立 `gtv_live_` 金鑰，設為環境變數 `GPUTW_MODEL_KEY`。它和 `GPUTW_API_KEY`（`gputw_live_`）是不同的金鑰。

## 其他框架

任何支援 [Agent Skills](https://agentskills.io) 格式（`SKILL.md` + `references/` + `scripts/`）的代理程式：把本資料夾放進其 skills 目錄即可。
