# コマンドライン

パッケージには 2 つのプログラムがあります。

- `gputw-mcp.exe` は、クライアントに MCP を提供し、GPUtw MCP Manager を開きます。
- `gputw-mcp-cli.exe` は、キーと Skill を扱うコンソールツールです。

どちらも展開した `GPUtw-MCP` フォルダーから実行してください。

## gputw-mcp.exe {#gputw-mcp-exe}

```text
gputw-mcp.exe --stdio [--key <name>] | --keys | --version | --check-updates
```

| 使い方 | 動作 |
| --- | --- |
| `--stdio` | stdio で MCP を提供します。MCP クライアントのコマンドにはこれを指定します。 |
| `--stdio --key <name>` | 上と同じですが、名前付きキー `<name>` を使います。そのキーが見つからない場合、接続は開始しません。 |
| 引数なし、または `--keys` | GPUtw MCP Manager を開きます。 |
| `--version` | バージョンを表示します。 |
| `--check-updates` | GitHub と npm の公式バージョンを確認し、JSON で出力します。 |

API キーそのものを引数として渡さないでください。どちらのプログラムも受け付けません。

## gputw-mcp-cli.exe {#gputw-mcp-cli-exe}

引数なしで `.\gputw-mcp-cli.exe` を実行するとすべてのコマンドが表示されます。`--json` を付けるとプログラムで読み取りやすい形式で出力します。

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

### キー {#keys}

| コマンド | 動作 |
| --- | --- |
| `key list [--check]` | 名前付きキーを一覧表示します。名前、既定かどうか、有効期限、状態、キーの末尾、接続で使用中かどうかを表示します。 |
| `key add <name>` | 新しい名前付きキーを保存します。入力したキーを画面に表示せずに受け付けます。`--stdin` を付けると標準入力から読み取ります。`--no-check` を付けない限り、キーは GPUtw で確認されます。拒否されたキーは保存されません。 |
| `key rotate <name>` | 既存の名前のキーを置き換えます。有効期限と確認履歴はリセットされます。 |
| `key rename <old-name> <new-name>` | キーの名前を変更します。`--key <old-name>` で登録した MCP クライアントは変更してください。 |
| `key remove <name> [--yes]` | このコンピューターからキーを削除します。GPUtw 上では有効なままです。対話型のコンソールがない場合は `--yes` が必要です。 |
| `key default [<name>\|--clear]` | 既定のキーを表示、設定、または解除します。 |
| `key check [<name>\|--all]` | キーを GPUtw で確認します。 |
| `key expires <name> <yyyy-mm-dd>\|never` | キーの有効期限を設定または解除します。 |
| `key command [<name>] [--client codex\|json]` | Codex 用の登録コマンド、または JSON 形式の設定を出力します。入るのはキーの名前だけで、キーそのものは決して入りません。 |
| `key resolve [--key <name>]` | `--stdio` がどのキーを使うか、またそのキーの取得元を表示します。 |
| `key import-env` | ユーザー環境変数 `GPUTW_API_KEY` を名前付きキーとして取り込みます。`--remove-env` を付けると、取り込み後に変数を削除します。 |

キーの名前には英小文字、数字、アンダースコア、ハイフンを使います。先頭は英字または数字で、長さは 32 文字までです。

### Skill {#skill}

| コマンド | 動作 |
| --- | --- |
| `skill install <project-folder>` | パッケージ内の Skill を導入します。`--agent` で `claude`、`codex`、`gemini` から選びます。既定では 3 つすべてです。 |
| `skill update <project-folder>` | 1 つのプロジェクトを更新します。`--force <file>` または `--force-all` を付けない限り、ローカルの変更は残ります。`--downgrade` を付けると、*Newer than package* のコピーをこのパッケージの Skill に戻します。 |
| `skill update --all` | 固定されていないすべてのプロジェクトを更新します。`--all` と組み合わせられるのは `--force-all` だけです。 |
| `skill status [<project-folder>]` | プロジェクトのフォルダー、AI ツール、バージョン、状態を表示します。 |
| `skill diff <project-folder> [<file>]` | パッケージ内の版に対するローカルの変更を表示します。 |
| `skill pin` / `skill unpin` | プロジェクトを `skill update --all` の対象外にするか、対象に戻します。 |
| `skill list` | Skill を導入したプロジェクトを一覧表示します。 |

### 接続 {#connections}

`connections` は現在の接続を一覧表示します。プロセス ID、クライアント、キー、キーの取得元、接続の開始時刻を表示します。
