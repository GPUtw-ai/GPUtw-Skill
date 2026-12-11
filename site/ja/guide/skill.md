# GPUtw Skill

パッケージには、`upstream.json` で固定したリリースの GPUtw 公式 Skill が含まれています。Skill は、AI アシスタントに GPUtw の使い方を教える GPUtw の知識パックです。GPUtw MCP はこれをプロジェクトのフォルダーに導入し、そのコピーを最新の状態に保ちます。

## GPUtw MCP Manager から導入する {#install-from-gputw-mcp-manager}

GPUtw MCP Manager の **Skill** タブを開き、**Install in folder…**（フォルダーに導入）を選びます。プロジェクトのフォルダーを選び、続いて Skill を導入する AI ツールを選びます。

::: info 注記
アプリの画面は英語で表示されます。
:::

<figure class="doc-figure">

![GPUtw MCP Manager の Skill タブ](/screenshots/en/manager-skill.png)

<figcaption>GPUtw MCP Manager の Skill タブ</figcaption>
</figure>

一覧には、各プロジェクトのフォルダーと、その AI ツール、Skill のバージョン、状態が表示されます。**Update**、**Update all**、**Pin** / **Unpin**、**Open folder** は選択したプロジェクトに対して動作します。

| 状態 | 意味 |
| --- | --- |
| Up to date | コピーがパッケージ内の Skill と一致しています。 |
| Update available | パッケージにコピーより新しい Skill があります。 |
| Local changes | 一部のファイルが GPUtw MCP の導入時と異なります。更新してもそれらは残ります。 |
| Pinned | `Update all` と `skill update --all` の対象外です。 |
| Newer than package | このコピーはより新しいパッケージで導入されたものです。更新では変更しません。 |

## PowerShell から導入する {#install-from-powershell}

```powershell
.\gputw-mcp-cli.exe skill install C:\work\my-project
.\gputw-mcp-cli.exe skill status
.\gputw-mcp-cli.exe skill update --all
```

`--agent claude,codex,gemini` で対象の AI ツールを選べます。既定では 3 つすべてです。

## Skill の導入先 {#where-the-skill-goes}

| AI ツール | プロジェクト内の場所 |
| --- | --- |
| Claude Code | `.claude\skills\gputw\`。`commands\gputw-*.md` は `.claude\commands\` にもコピーします |
| Codex、Gemini CLI | `.agents\skills\gputw\`（両方で 1 つを共有） |

各コピーには導入したファイルを記録する `.gputw-skill.json` ファイルがあるため、コピーをコミットすれば、チームメンバーも同じ方法で更新できます。

## 更新しても変更は残ります {#updates-keep-your-changes}

更新では、変更していないファイルだけを置き換えます。

- ローカルの変更は残します。
- 削除したファイルは戻しません。
- 自分で追加したファイルには決して触れません。

`skill diff` でパッケージ内の版との差分を確認でき、`--force <file>` または `--force-all` を付けると上書きします。`skill pin` で固定したプロジェクトは `skill update --all` の対象外になります。

::: tip 自分で clone した Skill は安全です
`.gputw-skill.json` のないフォルダー（自分で clone した Skill など）は決して変更しません。
:::

## Newer than package {#newer-than-package}

新しい Skill を使うには、新しいパッケージを導入してください。古いパッケージが、新しいパッケージで導入したコピーをダウングレードすることはありません。そのプロジェクトは **Newer than package**（パッケージより新しい）と表示され、`--force-all` を付けても更新の対象外です。意図して戻す場合は、そのプロジェクトだけに次のコマンドを実行します。

```powershell
.\gputw-mcp-cli.exe skill update C:\work\my-project --downgrade
```
