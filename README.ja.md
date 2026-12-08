[![GPUtw MCP for Windows のバナー](assets/banner.png)](#クイックスタート)

# GPUtw MCP for Windows

[English](README.md) · [繁體中文](README.zh-TW.md) · **日本語** · [한국어](README.ko.md)

[![Windows x64](https://img.shields.io/badge/Windows-x64-1769e0?style=flat-square)](#クイックスタート)
[![Rust MSVC](https://img.shields.io/badge/Rust-MSVC-d04a22?style=flat-square&logo=rust&logoColor=white)](#ビルドとテスト)
[![MCP stdio](https://img.shields.io/badge/MCP-stdio-147d85?style=flat-square)](#構成)
[![GPUtw 公式リポジトリ](https://img.shields.io/badge/Upstream-GPUtw-2555b3?style=flat-square)](https://github.com/GPUtw-ai/GPUtw-Skill/releases)

GPUtw 公式 MCP サーバーを Windows で使うためのポータブルランチャーです。MCP クライアントが接続すると、Rust 製のランチャーがサーバーを起動します。通知領域のアイコンで接続状況の確認、サーバーの停止、公式リリースの確認ができます。配布ファイルには公式サーバーと、その実行に必要な Node.js を同梱しています。

## クイックスタート

1. `GPUtw-MCP-windows-x64.zip` を展開します。移動するときは `GPUtw-MCP` フォルダーごと移動してください。
2. 展開したフォルダーで PowerShell を開き、次のコマンドで Codex にランチャーを登録します。

   ```powershell
   codex mcp add gputw -- (Join-Path $PWD 'gputw-mcp.exe') --stdio
   codex mcp get gputw
   ```

3. Codex を再起動し、`list-gpus` で公開 GPU カタログを取得するよう依頼します。stdio に対応するほかの MCP クライアントでは、コマンドに `gputw-mcp.exe` の絶対パス、引数に `--stdio` を指定します。

公開カタログは API キーなしで取得できます。アカウント情報の取得や管理に使うツールを利用する場合は、MCP クライアントの設定でこのサーバーに `GPUTW_API_KEY` を指定してから、クライアントを開き直してください。この方法ではランチャーだけがキーを受け取ります。

```powershell
codex mcp add gputw --env GPUTW_API_KEY=あなたのキー -- (Join-Path $PWD 'gputw-mcp.exe') --stdio
```

ランチャーは Windows のユーザー環境変数 `GPUTW_API_KEY` も読み取ります。この方法ではキーが平文でレジストリに保存され、起動するすべてのプログラムに渡されます。クライアントでサーバーごとの環境変数を設定できない場合にだけ使ってください。

## セキュリティ上の注意

- `GPUtw-MCP` フォルダーは、自分だけが書き込める場所に置いてください。このフォルダーを変更できる人は、ランチャーや同梱の Node.js を差し替えられます。
- ランチャーは公式 MCP を起動する前に `NODE_OPTIONS`、`NODE_PATH`、`NODE_COMPILE_CACHE`、`NODE_TLS_REJECT_UNAUTHORIZED` を取り除きます。独自の証明機関を使うネットワークでは `NODE_EXTRA_CA_CERTS` を使ってください。

## 通知領域

| 状態または操作 | 動作 |
| --- | --- |
| 黄のアイコン | MCP サーバーを起動しています。 |
| 緑のアイコン | 公式サーバーが MCP の初期化要求に応答しました。 |
| **關閉 GPUtw MCP**（GPUtw MCP を停止） | このパッケージで起動したローカルの MCP セッションをすべて終了し、アイコンを消します。クラウド上の GPU インスタンスは稼働を続けます。 |
| **檢查官方更新**（公式の更新を確認） | GitHub と npm の公式バージョンをすぐに確認します。 |
| **官方發行紀錄**（公式リリースノート） | GPUtw の GitHub Releases ページを開きます。 |

同じ Windows セッション内のクライアントは 1 つのアイコンを共有します。最後のクライアントが切断されるとアイコンが消えます。アイコンが表示されない場合は、タスクバーの通知領域で隠れているインジケーターを表示してください。

## 構成

```text
MCP クライアント ── stdio ── Rust ランチャー ── stdio ── GPUtw 公式 MCP
                                 └── Windows 通知領域と更新通知
```

このリポジトリでは Windows への統合とパッケージの作成を管理しています。MCP ツールと API の動作は、GPUtw が公式リポジトリで管理しています。[upstream.json](upstream.json) には、同梱する内容を特定するための GitHub リリースタグ、npm 上の MCP バージョン、ソースコミット、整合性の検証に使う値を記録しています。Skill リポジトリのリリースは GitHub、MCP サーバーは npm で公開されるため、バージョン番号は別々に更新されることがあります。[GPUtw MCP のドキュメント](https://gputw.ai/zh-TW/docs/ai-assistant)

## 公式の更新

MCP の接続中、ランチャーは Windows ユーザーごとに 1 日 1 回を上限として、安定版リリースの有無をバックグラウンドで確認します。GitHub のリリースまたは npm の MCP パッケージに新しいバージョンがあると通知を表示します。新しい配布ファイルをビルドして導入するまでは、同梱済みのサーバーを引き続き使用します。

両方の配布元を確認するには、展開したフォルダーで次のコマンドを実行します。

```powershell
& .\gputw-mcp.exe --check-updates | ConvertFrom-Json
```

### 同梱するリリースを更新する

1. [公式リリースノート](https://github.com/GPUtw-ai/GPUtw-Skill/releases)を読み、同梱する正確なタグと npm バージョンを選びます。ソースをチェックアウトしたフォルダーで、その組み合わせをプレビューします。以下は現在固定している `v1.3.0` と `1.2.0` の例です。

   ```powershell
   .\update-upstream.ps1 -RepoTag v1.3.0 -McpVersion 1.2.0
   ```

2. 出力に表示されたプレビューフォルダーで、生成された `candidate-upstream.json` と `bundle-imports.txt` を開きます。ソースコミット、単体で実行できるバンドルのインポート先、組み込まれている依存関係のライセンス表記を確認してから適用します。

   ```powershell
   .\update-upstream.ps1 -ReviewedManifest 'path\to\candidate-upstream.json'
   .\package-windows.ps1 -VerifyUpstream
   ```

3. パッケージを再ビルドしてデスクトップ統合テストを実行し、バージョン固定情報と必要な互換性対応をコミットします。導入済みのパッケージを置き換える前に、起動中の MCP セッションを終了してください。

## ビルドとテスト

Windows x64、Rust MSVC ツールチェーン、Windows SDK、PowerShell 7、Windows の `tar.exe` を使用します。初回ビルドには、バージョンを固定した公式配布物へのアクセスが必要です。

```powershell
.\package-windows.ps1
cargo test --locked --manifest-path tray/Cargo.toml
python -m unittest discover -s tests -v
```

ビルドすると `dist/GPUtw-MCP` と `dist/GPUtw-MCP-windows-x64.zip` が生成されます。デスクトップ統合テストには Python 3.10 以降と、エクスプローラーが起動している Windows セッションが必要です。MCP の初期化、通知領域へのアイコン登録、複数クライアントの一括終了、再接続を確認します。

## コントリビュート

不具合を報告する際は、ランチャーのバージョン、配布物に含まれる `upstream.json`、Windows のバージョン、使用している MCP クライアント、再現手順を記載してください。ログを共有する前に、API キーやアカウント固有の情報を削除してください。stdio や通知領域アイコンを変更した場合は、提出前にデスクトップ統合テストを実行してください。

## ライセンスとクレジット

配布物の `licenses/` フォルダーには、GPUtw MCP、Node.js、同梱の依存関係に関するライセンスと著作権表記を収録しています。独自に管理している Windows ランチャーのライセンスは未定です。
