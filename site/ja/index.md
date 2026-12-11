---
layout: home
title: GPUtw MCP for Windows
hero:
  name: GPUtw MCP
  text: for Windows
  tagline: GPUtw 公式 MCP サーバーのためのポータブルランチャーです。接続、API キー、GPUtw Skill、プラットフォームの稼働状況を、通知領域の 1 つのアイコンにまとめています。
  image:
    src: /screenshots/app-icon.png
    alt: GPUtw MCP のアイコン
  actions:
    - theme: brand
      text: クイックスタート
      link: /ja/guide/getting-started
    - theme: alt
      text: コマンドライン
      link: /ja/reference/cli
infographic:
  heading: 全体のしくみ
  flow:
    - MCP クライアント
    - gputw-mcp.exe --stdio
    - GPUtw 公式 MCP
  blocks:
    - code: Connection
      title: AI ツールと一緒に起動
      lead: MCP クライアントが接続すると、ランチャーが同梱のサーバーを起動し、アイコンを 1 つ表示します。
      points:
        - サーバーの起動中は黄、MCP の初期化に応答すると緑のアイコン
        - 同じ Windows セッション内のクライアントは 1 つのアイコンを共有
        - 最後のクライアントが切断するとアイコンが消える
      link: /ja/guide/notification-area
      linkText: 通知領域
    - code: Keys
      title: 名前付き API キー
      lead: キーは Windows の資格情報マネージャーに保存され、接続ごとに名前で 1 つを選べます。
      points:
        - "<code>--stdio --key &lt;name&gt;</code> でキーを選択。指定しない場合は既定のキー"
        - 登録コマンドにはキーの名前だけが入り、キーそのものは決して入らない
        - 有効期限の 14 日前、3 日前、当日に通知
      link: /ja/guide/api-keys
      linkText: API キー
    - code: Platform
      title: GPUtw プラットフォームの稼働状況
      lead: MCP の接続中は、アイコンのメニューにプラットフォームの稼働状況と掲載中のお知らせが表示されます。
      points:
        - プロセスがアイコンを取得したときと、その後 10 分ごとに読み込み
        - 重要なお知らせ、稼働状況の悪化、正常への復帰を通知で表示
        - キーは送信しない
      link: /ja/guide/notification-area#platform-status-and-announcements
      linkText: プラットフォームの稼働状況
    - code: Skill
      title: プロジェクトに GPUtw Skill を
      lead: 公式 Skill を導入すると、Claude Code、Codex、Gemini CLI が GPUtw の使い方を学びます。
      points:
        - 更新してもローカルの変更は残る
        - 固定したプロジェクトは一括更新の対象外
        - 古いパッケージが新しいコピーをダウングレードすることはない
      link: /ja/guide/skill
      linkText: GPUtw Skill
---

<HomeInfographic />
