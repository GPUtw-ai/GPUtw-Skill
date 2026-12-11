# 公式の更新

MCP の接続中、ランチャーは Windows ユーザーごとに 1 日 1 回を上限として、安定版リリースの有無をバックグラウンドで確認します。GitHub のリリースまたは npm の MCP パッケージに新しいバージョンがあると通知を表示します。新しい配布ファイルをビルドして導入するまでは、同梱済みのサーバーを引き続き使用します。

両方の配布元を確認するには、展開したフォルダーで次のコマンドを実行します。

```powershell
& .\gputw-mcp.exe --check-updates | ConvertFrom-Json
```

通知領域のメニューにも **Check upstream updates** と **Upstream release notes** があります。

## 同梱するリリースを更新する {#update-the-bundled-release}

1. [GitHub の公式リリースノート](https://github.com/GPUtw-ai/GPUtw-Skill/releases)を読み、同梱する正確なタグと npm バージョンを選びます。ソースをチェックアウトしたフォルダーで、その組み合わせをプレビューします。以下は現在固定している `v1.3.0` と `1.2.0` の例です。

   ```powershell
   .\update-upstream.ps1 -RepoTag v1.3.0 -McpVersion 1.2.0
   ```

2. 出力に表示されたプレビューフォルダーで、生成された `candidate-upstream.json` と `bundle-imports.txt` を開きます。ソースコミット、単体で実行できるバンドルのインポート先、組み込まれている依存関係のライセンス表記を確認してから適用します。

   ```powershell
   .\update-upstream.ps1 -ReviewedManifest 'path\to\candidate-upstream.json'
   .\package-windows.ps1 -VerifyUpstream
   ```

3. パッケージを再ビルドしてデスクトップ統合テストを実行し、バージョン固定情報と必要な互換性対応をコミットします。導入済みのパッケージを置き換える前に、起動中の MCP セッションを終了してください。
