# クイックスタート

GPUtw MCP for Windows は、GPUtw 公式 MCP サーバーのためのポータブルランチャーです。MCP クライアントが接続すると、Rust 製のランチャーがサーバーを起動し、通知領域にアイコンを 1 つ表示します。このアイコンで状態の確認、サーバーの停止、公式リリースの確認ができます。配布ファイルには公式サーバーと、その実行に使う Node.js ランタイムが含まれているため、ほかにインストールするものはありません。

## インストール {#install}

1. GitHub の最新リリースから `GPUtw-MCP-windows-x64.zip` をダウンロードします。このサイト上部の **ダウンロード** メニューにリンクがあります。
2. 展開し、`GPUtw-MCP` フォルダーをまとめたまま扱ってください。自分だけが書き込める場所に置きます（[セキュリティ上の注意](./security)を参照）。

::: warning 一時フォルダーから実行しない
ZIP から直接、または一時フォルダーからランチャーを実行すると、GPUtw MCP Manager に警告が表示され、登録コマンドをコピーできません。先にフォルダー全体を恒久的な場所に展開してください。
:::

## AI ツールに登録する {#register-with-your-ai-tool}

展開したフォルダーで PowerShell を開き、Codex にランチャーを登録します。

```powershell
codex mcp add gputw -- (Join-Path $PWD 'gputw-mcp.exe') --stdio
codex mcp get gputw
```

Codex を再起動し、`list-gpus` で公開 GPU カタログを取得するよう依頼します。

stdio に対応するほかの MCP クライアントでは、コマンドに `gputw-mcp.exe` の絶対パス、引数に `--stdio` を指定します。

## GPUtw MCP Manager を開く {#open-gputw-mcp-manager}

`gputw-mcp.exe` をダブルクリックすると **GPUtw MCP Manager** が開きます。**Keys**（キー）タブには API キーと、それを使用中の接続が表示されます。**Skill** タブでは GPUtw Skill をプロジェクトに導入します。

::: info 注記
アプリの画面は英語で表示されます。
:::

<figure class="doc-figure">

![GPUtw MCP Manager の Keys タブ](/screenshots/en/manager-keys.png)

<figcaption>GPUtw MCP Manager の Keys タブ</figcaption>
</figure>

管理ウィンドウが最初の手順を案内します。

1. **キーを追加する**: **Add key…** をクリックし、GPUtw で作成したキーを貼り付けます。
2. **AI ツールに接続する**: **Connect to AI tool…** をクリックし、表示された登録コマンドを PowerShell で実行します。
3. **試してみる**: AI ツールを開き直し、GPUtw のインスタンスを一覧表示するよう依頼します。

公開カタログはキーなしで取得できます。アカウント向けのツールにはキーが必要です。[API キー](./api-keys)を参照してください。

## 次のステップ {#next-steps}

- [API キー](./api-keys): 名前付きキー、既定のキー、接続がどのキーを使うか。
- [GPUtw Skill](./skill): AI アシスタントに GPUtw の使い方を教えます。
- [通知領域](./notification-area): アイコンとメニューに表示される内容。
