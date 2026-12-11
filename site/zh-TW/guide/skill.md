# GPUtw Skill

套件內附 GPUtw 官方 Skill，版本為 `upstream.json` 固定的發行版本。Skill 是 GPUtw 的知識套件，讓 AI 助理學會使用 GPUtw。GPUtw MCP 會把它安裝到你的專案資料夾，並讓這些副本保持最新。

## 從「GPUtw MCP 管理」安裝 {#install-from-gputw-mcp-manager}

開啟「GPUtw MCP 管理」的 **「Skill」** 分頁，選擇 **「安裝到資料夾…」**。先選專案資料夾，再選要安裝 Skill 的 AI 工具。

<figure class="doc-figure">

![「GPUtw MCP 管理」的「Skill」分頁](/screenshots/zh-TW/manager-skill.png)

<figcaption>「GPUtw MCP 管理」的「Skill」分頁</figcaption>
</figure>

清單列出每個專案資料夾的 AI 工具、Skill 版本與狀態。**「更新」**、**「全部更新」**、**「釘選」** / **「解除釘選」** 與 **「開啟資料夾」** 作用於選取的專案。

| 狀態 | 意義 |
| --- | --- |
| 最新 | 副本與套件內的 Skill 相同。 |
| 可更新 | 套件內的 Skill 比副本新。 |
| 有本地修改 | 有些檔案與 GPUtw MCP 安裝的內容不同；更新時會保留這些檔案。 |
| 已釘選 | 「全部更新」與 `skill update --all` 會略過這個專案。 |
| 比套件新 | 這個副本由較新的套件安裝；更新時不會更動它。 |

## 從 PowerShell 安裝 {#install-from-powershell}

```powershell
.\gputw-mcp-cli.exe skill install C:\work\my-project
.\gputw-mcp-cli.exe skill status
.\gputw-mcp-cli.exe skill update --all
```

用 `--agent claude,codex,gemini` 選擇 AI 工具，預設三者全選。

## Skill 安裝的位置 {#where-the-skill-goes}

| AI 工具 | 專案中的位置 |
| --- | --- |
| Claude Code | `.claude\skills\gputw\`；`commands\gputw-*.md` 另外複製到 `.claude\commands\` |
| Codex、Gemini CLI | `.agents\skills\gputw\`（兩者共用一份） |

每個副本都有 `.gputw-skill.json` 記錄安裝了哪些檔案，所以可以把副本提交到 git，隊友也能用同樣方式更新。

## 更新會保留你的修改 {#updates-keep-your-changes}

更新只取代你沒改過的檔案：

- 保留你的本地修改。
- 不放回你刪掉的檔案。
- 一律不碰你自己新增的檔案。

`skill diff` 列出你的修改與套件內版本的差異，加上 `--force <file>` 或 `--force-all` 會覆蓋這些修改。`skill pin` 讓 `skill update --all` 略過某個專案。

::: tip 你自己 clone 的副本不受影響
沒有 `.gputw-skill.json` 的資料夾（例如你自己 clone 的 Skill）一律不會更動。
:::

## 比套件新 {#newer-than-package}

要取得新版 Skill，請安裝新版套件。較舊的套件一律不會把較新套件安裝的副本降版：這種專案顯示為 **「比套件新」**，更新時會略過，加上 `--force-all` 也一樣。確定要換回舊版時，對那一個專案執行：

```powershell
.\gputw-mcp-cli.exe skill update C:\work\my-project --downgrade
```
