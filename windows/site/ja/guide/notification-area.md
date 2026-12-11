# 通知領域

MCP クライアントが接続している間、GPUtw MCP は Windows の通知領域にアイコンを 1 つ表示します。同じ Windows セッション内のクライアントは 1 つのアイコンを共有し、最後のクライアントが切断されるとアイコンが消えます。アイコンが表示されない場合は、タスクバーの通知領域で隠れているインジケーターを表示してください。

::: info 注記
アプリの画面は英語で表示されます。
:::

<figure class="doc-figure doc-figure--inline">
  <img src="/screenshots/tray-starting.png" alt="黄のアイコン">
  <span>起動中</span>
  <img src="/screenshots/tray-connected.png" alt="緑のアイコン">
  <span>接続済み</span>
</figure>

## メニュー {#the-menu}

アイコンを右クリックするとメニューが開きます。

<figure class="doc-figure">

![通知領域のメニュー](/screenshots/en/tray-menu.png)

<figcaption>通知領域のメニュー</figcaption>
</figure>

| 状態または操作 | 動作 |
| --- | --- |
| 黄のアイコン | MCP サーバーを起動しています。 |
| 緑のアイコン | 公式サーバーが MCP の初期化要求に応答しました。 |
| **Key: …** | この接続で使っているキーを示し、GPUtw に拒否された場合や有効期限が近い場合は注記します。 |
| **Manage…** | GPUtw MCP Manager を開きます。 |
| **Platform status: …** | GPUtw プラットフォームが正常か、機能が低下しているか、障害が発生しているかを示します。クリックすると状況ページを開きます。 |
| **Platform announcements (N)** | 掲載中の GPUtw プラットフォームのお知らせを一覧表示します。いずれかをクリックすると状況ページを開きます。 |
| **Stop GPUtw MCP** | このパッケージで起動したローカルの MCP セッションをすべて終了し、アイコンを消します。クラウド上の GPU インスタンスは稼働を続けます。 |
| **Check upstream updates** | GitHub と npm の公式バージョンをすぐに確認します。 |
| **Upstream release notes** | GPUtw の GitHub Releases ページを開きます。 |

メニューと通知は、Windows の表示言語が繁体字中国語の場合は繁体字中国語、それ以外は英語で表示されます。

## キーに関する通知 {#key-notifications}

名前付きキーが見つからない場合や拒否された場合は通知が表示されます。また、有効期限の 14 日前、3 日前、当日にも通知します。`--key` で指定したキーが見つからない接続は開始しません。拒否されたキーでも接続は開始しますが、アカウント向けのツールは動作しません。

## プラットフォームの稼働状況とお知らせ {#platform-status-and-announcements}

アイコンを持つプロセスは、アイコンを取得したときと、その後 10 分ごとに `api.gputw.ai` から GPUtw プラットフォームの稼働状況とお知らせを読み込みます。キーは送信せず、リダイレクトにも従いません。

- 新しい重要なお知らせ、プラットフォームの稼働状況の悪化、正常への復帰は通知で表示します。同時に複数ある場合は 1 つの通知にまとめます。
- その他のお知らせはメニューにだけ表示されます。
- 通知またはメニュー項目をクリックすると、Windows の表示言語に応じて繁体字中国語、日本語、英語のいずれかの状況ページが開きます。

## 公式の更新 {#upstream-updates}

MCP の接続中、ランチャーは Windows ユーザーごとに 1 日 1 回を上限として、安定版の公式リリースの有無もバックグラウンドで確認します。[公式の更新](../reference/upstream-updates)を参照してください。
