# セキュリティ上の注意

- `GPUtw-MCP` フォルダーは、自分だけが書き込める場所に置いてください。このフォルダーを変更できる人は、ランチャーや同梱の Node.js を差し替えられます。
- ランチャーは公式 MCP を起動する前に `NODE_OPTIONS`、`NODE_PATH`、`NODE_COMPILE_CACHE`、`NODE_TLS_REJECT_UNAUTHORIZED` を取り除きます。独自の証明機関を使うネットワークでは `NODE_EXTRA_CA_CERTS` を使ってください。
- `gputw-mcp.exe` と `gputw-mcp-cli.exe` は、実行時に読み込む DLL を System32 からのみ探します。API キーを含むコマンドライン引数は受け付けず、画面にはキーの末尾 4 文字だけを表示します。
- Skill の導入では、選んだプロジェクト内の `.claude\skills\gputw\`、`.claude\commands\gputw-*.md`、`.agents\skills\gputw\` にだけ書き込みます。シンボリックリンクとジャンクションは拒否し、パッケージ内の各 Skill ファイルを `upstream.json` で固定した SHA-256 と照合します。

## キーの保存場所 {#where-keys-are-kept}

名前付きキーは、ファイルではなく、使用中の Windows アカウントの資格情報マネージャーに保存されます。登録コマンドに入るのはキーの名前だけで、キーそのものは決して入りません。

ユーザー環境変数 `GPUTW_API_KEY` はキーを平文でレジストリに保存し、起動するすべてのプログラムに渡します。代わりに名前付きキーとして取り込んでください（[API キー](./api-keys#the-gputw-api-key-user-variable)を参照）。

## 問題の報告 {#reporting-a-problem}

ログを共有する前に、API キーやアカウント固有の情報を削除してください。不具合の報告に記載する内容は[ビルドとテスト](../reference/build-and-test#contributing)を参照してください。
