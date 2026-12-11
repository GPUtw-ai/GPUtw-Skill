# API キー

公開カタログはキーなしで取得できます。アカウント向けのツールを使うには、GPUtw の API キーを**名前付きキー**として保存します。名前付きキーを使うと、MCP クライアントごとに別のアカウントや権限範囲を使い分けられます。また、キーを更新したときは同じ名前のまま古いキーを置き換えられます。

## GPUtw MCP Manager でキーを追加する {#add-a-key-in-gputw-mcp-manager}

`gputw-mcp.exe` をダブルクリックして **GPUtw MCP Manager** を開き、**Add key…**（キーを追加）を選びます。キーを貼り付けます。キーは画面に表示されません。有効期限の設定、既定のキーへの指定、保存後のクリップボードの消去もできます。

::: info 注記
アプリの画面は英語で表示されます。
:::

<figure class="doc-figure">

![Add key ダイアログ](/screenshots/en/dialog-add-key.png)

<figcaption>Add key</figcaption>
</figure>

保存すると、キーが GPUtw で確認されます。GPUtw に拒否された場合（HTTP 401）は、戻って修正するか、そのまま保存するかを選べます。GPUtw に接続できない場合、キーは *Not checked*（未確認）として保存されます。

**Keys** タブには、すべての名前付きキーが、既定のキーの印、有効期限、状態、キーの末尾 4 文字、接続で使用中かどうかとともに一覧表示されます。**Replace key…**、**Rename…**、**Set as default**、**Remove…**、**Check status** は選択したキーに対して動作します。**Active connections** には、現在の各接続がどのキーを使っているかが表示されます。

<figure class="doc-figure">

![3 つの名前付きキーがある GPUtw MCP Manager の Keys タブ](/screenshots/en/manager-keys.png)

<figcaption>名前付きキーと現在の接続</figcaption>
</figure>

## AI ツールを接続する {#connect-an-ai-tool}

**Connect to AI tool…** を選ぶと、Codex 用の登録コマンド（PowerShell）または JSON 形式の設定をコピーできます。名前付きキーか、既定のキー（`--key` なし）を選びます。コマンドに入るのはキーの名前だけで、キーそのものは決して入りません。

<figure class="doc-figure">

![Connect to AI tool ダイアログ](/screenshots/en/dialog-connect.png)

<figcaption>Connect to AI tool</figcaption>
</figure>

## コマンドラインを使う {#use-the-command-line}

PowerShell からは、代わりに `gputw-mcp-cli.exe` を使います。

```powershell
.\gputw-mcp-cli.exe key add school --default
codex mcp add gputw '--' (Join-Path $PWD 'gputw-mcp.exe') --stdio --key school
```

`key add` は、入力したキーを画面に表示せずに受け付けます。すべてのコマンドは[コマンドライン](../reference/cli)を参照してください。

## 接続が使うキー {#which-key-a-connection-uses}

名前付きキーは、使用中の Windows アカウントの資格情報マネージャーに保存されます。接続ごとに、次のうち最初に見つかったものを使います。

1. `--key` で指定したキー。そのキーが見つからない場合、接続は開始しません。
2. MCP クライアントでこのサーバーに設定した `GPUTW_API_KEY`。
3. 既定のキー。
4. ユーザー環境変数 `GPUTW_API_KEY`。

どれもない場合、接続で取得できるのは公開カタログだけです。どれが使われるかは次のコマンドで確認できます。

```powershell
.\gputw-mcp-cli.exe key resolve
```

::: warning サンドボックス内の AI ツール
AI ツールが資格情報マネージャーを読めないサンドボックスでランチャーを起動する場合は、代わりにクライアントでこのサーバーに `GPUTW_API_KEY` を設定してください。サンドボックスは別の Windows アカウントで動作することがあるため、その中で `gputw-mcp-cli.exe key add` を実行しないでください。キーがそのアカウントに保存されてしまいます。
:::

## 有効期限と状態 {#expiry-dates-and-status}

キーには有効期限を設定できます。有効期限とは、それを過ぎると GPUtw がキーを受け付けなくなる日付です。有効期限の 14 日前、3 日前、当日に通知でお知らせします。名前付きキーが見つからない場合や拒否された場合も通知されます。

| 状態 | 意味 |
| --- | --- |
| Valid | GPUtw がキーを受け付けています。 |
| Rejected | GPUtw が現在キーを拒否しています（HTTP 401）。有効期限切れや失効のほか、プラットフォームの障害の可能性もあります。 |
| Missing permission | キーは有効ですが、権限範囲が不足しています（HTTP 403）。 |
| Past expiry date | キーの有効期限を過ぎています。 |
| Expires in N days / Expires today | 有効期限が近づいています。 |
| Not checked | キーがまだ確認されていません。たとえば GPUtw に接続できなかった場合です。 |

*Rejected* と *Past expiry date* は同じではありません。GPUtw はキーを拒否する理由を示しません。

## ユーザー環境変数 GPUTW_API_KEY {#the-gputw-api-key-user-variable}

ユーザー環境変数 `GPUTW_API_KEY` はキーを平文でレジストリに保存し、起動するすべてのプログラムに渡します。この変数が設定されていると、管理ウィンドウが名前付きキーとして取り込むことを提案し、その後で変数の削除を提案します。コマンドラインからは `key import-env` を使います。

## キーの削除 {#removing-a-key}

キーを削除しても、削除されるのはこのコンピューター上のキーだけで、GPUtw 上では有効なままです。無効にするには GPUtw でキーを失効させてください。キーの名前を変更した場合は、`--key <old-name>` で登録した MCP クライアントを新しい名前に変更してください。変更しないと、次回の接続が拒否されます。
