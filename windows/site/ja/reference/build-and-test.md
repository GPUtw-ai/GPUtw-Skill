# ビルドとテスト

Windows x64、Rust MSVC ツールチェーン、Windows SDK、PowerShell 7、Windows の `tar.exe` を使用します。初回ビルドには、バージョンを固定した公式配布物へのアクセスが必要です。

```powershell
.\package-windows.ps1
cargo test --locked --manifest-path tray/Cargo.toml
python -m unittest discover -s tests -v
```

ビルドすると、`gputw-mcp.exe` と `gputw-mcp-cli.exe` を含む `dist/GPUtw-MCP` と、`dist/GPUtw-MCP-windows-x64.zip` が生成されます。

## デスクトップ統合テスト {#desktop-integration-test}

デスクトップ統合テストには Python 3.10 以降と、エクスプローラーが起動している対話型の Windows セッションが必要です。MCP の初期化、通知領域へのアイコン登録、複数クライアントの一括終了、再接続に加えて、独立したテストグループでの名前付きキーを確認します。一時プロジェクトへの Skill の導入、変更、更新も確認します。

## このドキュメント {#this-documentation}

このサイトは `site/` にあり、VitePress でビルドします。ビルドすると、すべての言語について、各ページとドキュメント全体の Markdown ファイルと PDF ファイルも出力します。

```powershell
cd site
npm ci
npx playwright install chromium
npm run build
```

`site/scripts/capture-screenshots.py` は、独立したテストグループのデモデータを使って、アプリの英語版と繁体字中国語版のスクリーンショットを撮影します。

## コントリビュート {#contributing}

不具合を報告する際は、ランチャーのバージョン、配布物に含まれる `upstream.json`、Windows のバージョン、使用している MCP クライアント、再現手順を記載してください。ログを共有する前に、API キーやアカウント固有の情報を削除してください。stdio や通知領域アイコンを変更した場合は、提出前にデスクトップ統合テストを実行してください。

## ライセンスとクレジット {#license-and-attribution}

配布物の `licenses/` フォルダーには、GPUtw MCP、Node.js、同梱の依存関係に関するライセンスと著作権表記を収録しています。独自に管理している Windows ランチャー自体は [MIT ライセンス](https://github.com/CXPhoenix/gputw-mcp-windows/blob/main/LICENSE)で公開しています。
