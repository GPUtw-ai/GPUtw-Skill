---
layout: home
title: GPUtw MCP for Windows
hero:
  name: GPUtw MCP
  text: for Windows
  tagline: GPUtw 官方 MCP 伺服器的可攜啟動器。一個通知區域圖示，涵蓋連線、你的金鑰、GPUtw Skill 與平台狀態。
  image:
    src: /screenshots/app-icon.png
    alt: GPUtw MCP 圖示
  actions:
    - theme: brand
      text: 快速開始
      link: /zh-TW/guide/getting-started
    - theme: alt
      text: 命令列
      link: /zh-TW/reference/cli
infographic:
  heading: 各部分如何搭配
  flow:
    - MCP 用戶端
    - gputw-mcp.exe --stdio
    - GPUtw 官方 MCP
  blocks:
    - code: Connection
      title: 隨 AI 工具啟動
      lead: MCP 用戶端連線時，啟動器會啟動內附的伺服器，並為它顯示一個圖示。
      points:
        - 伺服器啟動期間為黃燈，回覆 MCP 初始化後轉為綠燈
        - 同一個 Windows 工作階段的用戶端共用一個圖示
        - 最後一個連線結束時，圖示隨之移除
      link: /zh-TW/guide/notification-area
      linkText: 通知區域
    - code: Keys
      title: 具名金鑰
      lead: 金鑰存放在 Windows 認證管理員，每個連線可以依名稱選用一支。
      points:
        - "<code>--stdio --key &lt;name&gt;</code> 選擇金鑰；未指定時使用預設金鑰"
        - 登錄指令只寫金鑰名稱，一律不含金鑰本身
        - 到期日前 14 天、3 天與當天各提醒一次
      link: /zh-TW/guide/api-keys
      linkText: API 金鑰
    - code: Platform
      title: GPUtw 平台狀態
      lead: MCP 連線期間，圖示的選單會顯示平台狀態與進行中的平台公告。
      points:
        - 在行程取得圖示時讀取，之後每 10 分鐘讀取一次
        - 重要公告、平台狀態變差與恢復正常運作時會跳出通知
        - 不送出金鑰
      link: /zh-TW/guide/notification-area#platform-status-and-announcements
      linkText: 平台狀態
    - code: Skill
      title: 專案中的 GPUtw Skill
      lead: 安裝官方 Skill，讓 Claude Code、Codex 與 Gemini CLI 學會使用 GPUtw。
      points:
        - 更新時保留你的本地修改
        - 全部更新會略過已釘選的專案
        - 較舊的套件一律不會把較新的副本降版
      link: /zh-TW/guide/skill
      linkText: GPUtw Skill
---

<HomeInfographic />
