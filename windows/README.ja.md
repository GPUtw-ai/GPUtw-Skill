[![GPUtw MCP for Windows のバナー](assets/banner.png)](#クイックスタート)

# GPUtw MCP for Windows

[English](README.md) · [繁體中文](README.zh-TW.md) · **日本語** · [한국어](README.ko.md)

[![Windows x64](https://img.shields.io/badge/Windows-x64-1769e0?style=flat-square)](#クイックスタート)
[![Rust MSVC](https://img.shields.io/badge/Rust-MSVC-d04a22?style=flat-square&logo=rust&logoColor=white)](https://cxphoenix.github.io/gputw-mcp-windows/ja/reference/build-and-test)
[![MCP stdio](https://img.shields.io/badge/MCP-stdio-147d85?style=flat-square)](https://cxphoenix.github.io/gputw-mcp-windows/ja/reference/architecture)
[![GPUtw 公式リポジトリ](https://img.shields.io/badge/Upstream-GPUtw-2555b3?style=flat-square)](https://github.com/GPUtw-ai/GPUtw-Skill/releases)

GPUtw 公式 MCP サーバーを Windows で使うためのポータブルランチャーです。MCP クライアントが接続すると、Rust 製のランチャーがサーバーを起動します。通知領域のアイコンで接続状況の確認、サーバーの停止、公式リリースの確認ができます。配布ファイルには公式サーバーと、その実行に必要な Node.js を同梱しています。

> [!NOTE]
> **コミュニティ貢献で、現在は GPUtw 公式 Skill の一部です。** CXPh03n1x（FHSH）が開発し、2026-12-11 に [GPUtw-ai/GPUtw-Skill](https://github.com/GPUtw-ai/GPUtw-Skill) に収録されました。問題はそちらでご報告ください。CXPh03n1x さん、ありがとうございます！

## クイックスタート

1. `GPUtw-MCP-windows-x64.zip` を展開します。移動するときは `GPUtw-MCP` フォルダーごと移動してください。
2. 展開したフォルダーで PowerShell を開き、次のコマンドで Codex にランチャーを登録します。

   ```powershell
   codex mcp add gputw -- (Join-Path $PWD 'gputw-mcp.exe') --stdio
   codex mcp get gputw
   ```

3. Codex を再起動し、`list-gpus` で公開 GPU カタログを取得するよう依頼します。stdio に対応するほかの MCP クライアントでは、コマンドに `gputw-mcp.exe` の絶対パス、引数に `--stdio` を指定します。

## ドキュメント

アプリの画面を含む完全なドキュメントは **[https://cxphoenix.github.io/gputw-mcp-windows/ja/](https://cxphoenix.github.io/gputw-mcp-windows/ja/)** にあります。各ページは Markdown または PDF でダウンロードでき、上部の「ダウンロード」メニューからドキュメント全体をひとつのファイルで入手できます。

- [クイックスタート](https://cxphoenix.github.io/gputw-mcp-windows/ja/guide/getting-started)
- [API キー](https://cxphoenix.github.io/gputw-mcp-windows/ja/guide/api-keys)
- [GPUtw Skill](https://cxphoenix.github.io/gputw-mcp-windows/ja/guide/skill)
- [通知領域](https://cxphoenix.github.io/gputw-mcp-windows/ja/guide/notification-area)
- [セキュリティ](https://cxphoenix.github.io/gputw-mcp-windows/ja/guide/security)
- [コマンドライン](https://cxphoenix.github.io/gputw-mcp-windows/ja/reference/cli)
- [構成](https://cxphoenix.github.io/gputw-mcp-windows/ja/reference/architecture)
- [公式リリースの更新](https://cxphoenix.github.io/gputw-mcp-windows/ja/reference/upstream-updates)
- [ビルドとテスト](https://cxphoenix.github.io/gputw-mcp-windows/ja/reference/build-and-test)
- [変更履歴](https://cxphoenix.github.io/gputw-mcp-windows/ja/changelog)

## ライセンスとクレジット

配布物の `licenses/` フォルダーには、GPUtw MCP、Node.js、同梱の依存関係に関するライセンスと著作権表記を収録しています。独自に管理している Windows ランチャー自体は [MIT ライセンス](LICENSE)で公開しています。

## 作者

CXPh03n1x (FHSH)

## AI 利用について

本プロジェクトは Codex と Claude の支援を受けて構築しました。

## コントリビュート

Issue や Pull Request を出す前に [CONTRIBUTING.md](CONTRIBUTING.md) をお読みください。脆弱性の報告は [SECURITY.md](SECURITY.md) を参照してください。参加者は全員[行動規範](CODE_OF_CONDUCT.md)に従います。
