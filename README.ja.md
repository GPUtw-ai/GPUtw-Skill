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

### API キー

公開カタログは API キーなしで取得できます。アカウント向けのツールを使うには、GPUtw の API キーを名前付きキーとして保存します。`gputw-mcp.exe` をダブルクリックして **GPUtw MCP Manager** を開き、**Add key…** でキーを保存してから、**Connect to AI tool…** で登録コマンドをコピーしてください。コマンドに入るのはキーの名前だけで、キーそのものは入りません。PowerShell からは `gputw-mcp-cli.exe` を使います。

```powershell
.\gputw-mcp-cli.exe key add school --default
codex mcp add gputw '--' (Join-Path $PWD 'gputw-mcp.exe') --stdio --key school
```

名前付きキーは、使用中の Windows アカウントの資格情報マネージャーに保存されます。接続ごとに、次のうち最初に見つかったものを使います。`--key` で指定したキー（見つからない場合は接続を開始しません）、MCP クライアントでこのサーバーに設定した `GPUTW_API_KEY`、既定のキー、ユーザー環境変数 `GPUTW_API_KEY` の順です。どれが使われるかは `.\gputw-mcp-cli.exe key resolve` で確認できます。AI ツールが資格情報マネージャーを読めないサンドボックスでランチャーを起動する場合は、クライアントでこのサーバーに `GPUTW_API_KEY` を設定してください。サンドボックスは別の Windows アカウントで動作することがあるため、その中で `gputw-mcp-cli.exe key add` を実行しないでください。キーがそのアカウントに保存されてしまいます。

ユーザー環境変数 `GPUTW_API_KEY` はキーを平文でレジストリに保存し、起動するすべてのプログラムに渡します。管理ウィンドウから名前付きキーとして取り込めます。

引数なしで `.\gputw-mcp-cli.exe` を実行するとすべてのコマンドが表示されます。`--json` を付けるとプログラムで読み取りやすい形式で出力します。

### GPUtw Skill

パッケージには、`upstream.json` で固定したリリースの GPUtw 公式 Skill が含まれており、AI アシスタントに GPUtw の使い方を教えます。GPUtw MCP Manager の **Skill** タブで **Install in folder…** を選ぶか、PowerShell から次のように実行してプロジェクトに導入します。

```powershell
.\gputw-mcp-cli.exe skill install C:\work\my-project
.\gputw-mcp-cli.exe skill status
.\gputw-mcp-cli.exe skill update --all
```

| AI ツール | プロジェクト内の場所 |
| --- | --- |
| Claude Code | `.claude\skills\gputw\`。`commands\gputw-*.md` は `.claude\commands\` にもコピーします |
| Codex、Gemini CLI | `.agents\skills\gputw\`（両方で 1 つを共有） |

`--agent claude,codex,gemini` で対象の AI ツールを選べます。既定では 3 つすべてです。各コピーには導入したファイルを記録する `.gputw-skill.json` があるため、コピーを Git にコミットすれば、チームメンバーも同じ方法で更新できます。更新では変更していないファイルだけを置き換えます。ローカルの変更は残し、削除したファイルは戻さず、自分で追加したファイルには触れません。`skill diff` でパッケージ内の版との差分を確認でき、`--force <ファイル>` または `--force-all` を付けた場合だけ上書きします。`skill pin` で固定したプロジェクトは `skill update --all` の対象外になります。`.gputw-skill.json` のないフォルダー（自分で clone した Skill など）は変更しません。新しい Skill を使うには、新しいパッケージに入れ替えてください。古いパッケージが、新しいパッケージで導入したコピーをダウングレードすることはありません。そのプロジェクトは*Newer than package*（パッケージより新しい）と表示され、`--force-all` を付けても更新の対象外です。意図して戻す場合は、そのプロジェクトに `skill update <プロジェクトフォルダー> --downgrade` を実行します。

## セキュリティ上の注意

- `GPUtw-MCP` フォルダーは、自分だけが書き込める場所に置いてください。このフォルダーを変更できる人は、ランチャーや同梱の Node.js を差し替えられます。
- ランチャーは公式 MCP を起動する前に `NODE_OPTIONS`、`NODE_PATH`、`NODE_COMPILE_CACHE`、`NODE_TLS_REJECT_UNAUTHORIZED` を取り除きます。独自の証明機関を使うネットワークでは `NODE_EXTRA_CA_CERTS` を使ってください。
- `gputw-mcp.exe` と `gputw-mcp-cli.exe` は、実行時に読み込む DLL を System32 からのみ探します。API キーを含むコマンドライン引数は受け付けず、画面にはキーの末尾 4 文字だけを表示します。
- Skill の導入では、選んだプロジェクト内の `.claude\skills\gputw\`、`.claude\commands\gputw-*.md`、`.agents\skills\gputw\` にだけ書き込みます。シンボリックリンクとジャンクションは拒否し、パッケージ内の各 Skill ファイルを `upstream.json` で固定した SHA-256 と照合します。

## 通知領域

| 状態または操作 | 動作 |
| --- | --- |
| 黄のアイコン | MCP サーバーを起動しています。 |
| 緑のアイコン | 公式サーバーが MCP の初期化要求に応答しました。 |
| **Key: …** | この接続で使っているキーを示し、GPUtw に拒否された場合や有効期限が近い場合は注記します。 |
| **Manage…** | GPUtw MCP Manager を開きます。 |
| **Platform status: …** | GPUtw プラットフォームが正常か、パフォーマンスが低下しているか、障害が発生しているかを示します。クリックすると状況ページを開きます。 |
| **Platform announcements (N)** | 掲載中の GPUtw のお知らせを一覧表示します。いずれかをクリックすると状況ページを開きます。 |
| **Stop GPUtw MCP** | このパッケージで起動したローカルの MCP セッションをすべて終了し、アイコンを消します。クラウド上の GPU インスタンスは稼働を続けます。 |
| **Check upstream updates** | GitHub と npm の公式バージョンをすぐに確認します。 |
| **Upstream release notes** | GPUtw の GitHub Releases ページを開きます。 |

メニューと通知は、Windows の表示言語が繁体字中国語の場合は繁体字中国語、それ以外は英語で表示されます。名前付きキーが見つからない場合や GPUtw に拒否された場合は通知が表示されます。有効期限の 14 日前、3 日前、当日にもそれぞれ 1 回通知します。

アイコンを持つプロセスは、アイコンを取得したときと、その後 10 分ごとに `api.gputw.ai` から GPUtw プラットフォームの稼働状況とお知らせを読み込みます。キーは送信せず、リダイレクトにも従いません。新しい重要なお知らせ、稼働状況の悪化、正常への復帰は通知で表示します（同時に複数ある場合は 1 つの通知にまとめます）。その他のお知らせはメニューにだけ表示されます。通知またはメニュー項目をクリックすると、Windows の表示言語に応じて繁体字中国語、日本語、英語のいずれかの状況ページが開きます。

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

ビルドすると、`gputw-mcp.exe` と `gputw-mcp-cli.exe` を含む `dist/GPUtw-MCP` と、`dist/GPUtw-MCP-windows-x64.zip` が生成されます。デスクトップ統合テストには Python 3.10 以降と、サインイン済みでエクスプローラーが起動している Windows セッションが必要です。MCP の初期化、通知領域へのアイコン登録、複数クライアントの一括終了、再接続に加えて、独立したテストグループでの名前付きキーを確認します。

パッケージには、`upstream.json` で固定した Skill ファイルを収めた `skill\` フォルダーも含まれます。統合テストでは、一時プロジェクトへの Skill の導入、変更、更新も確認します。

## コントリビュート

不具合を報告する際は、ランチャーのバージョン、配布物に含まれる `upstream.json`、Windows のバージョン、使用している MCP クライアント、再現手順を記載してください。ログを共有する前に、API キーやアカウント固有の情報を削除してください。stdio や通知領域アイコンを変更した場合は、提出前にデスクトップ統合テストを実行してください。

## ライセンスとクレジット

配布物の `licenses/` フォルダーには、GPUtw MCP、Node.js、同梱の依存関係に関するライセンスと著作権表記を収録しています。独自に管理している Windows ランチャーのライセンスは未定です。
