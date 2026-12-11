# 構成

```text
MCP client ── stdio ── Rust launcher ── stdio ── Official GPUtw MCP
                            └── Windows tray and update notifications
```

MCP クライアントは `gputw-mcp.exe --stdio` を起動します。Rust 製のランチャーは、その接続で使う API キーを決定し、同梱の Node.js ランタイムで GPUtw 公式 MCP サーバーを起動して、両者の間で MCP メッセージを stdio で受け渡します。同じランチャーが、その Windows セッション内のすべてのクライアントのために通知領域のアイコンを保持します。

## このリポジトリが管理する範囲 {#what-this-repository-maintains}

このリポジトリでは Windows への統合とパッケージの作成を管理しています。MCP ツールと API の動作は、GPUtw が公式リポジトリで管理しています。

[`upstream.json`](https://github.com/CXPhoenix/gputw-mcp-windows/blob/main/upstream.json) には、同梱する内容を特定するための公式の GitHub リリースタグ、npm 上の MCP バージョン、ソースコミット、整合性の検証に使う値を固定しています。Skill リポジトリのリリースは GitHub、MCP サーバーは npm で公開されるため、バージョン番号は別々に更新されることがあります。

MCP ツールそのものについては [GPUtw MCP のドキュメント](https://gputw.ai/zh-TW/docs/ai-assistant)を参照してください。

## パッケージ {#the-package}

ビルドすると、`gputw-mcp.exe` と `gputw-mcp-cli.exe` を含む `dist/GPUtw-MCP` と、`dist/GPUtw-MCP-windows-x64.zip` が生成されます。パッケージには次のものも含まれます。

- GPUtw 公式 MCP サーバーと、その実行に使う Node.js ランタイム
- `skill\`: `upstream.json` で固定した Skill ファイル
- `licenses\`: GPUtw MCP、Node.js、同梱の依存関係に関するライセンスと著作権表記
