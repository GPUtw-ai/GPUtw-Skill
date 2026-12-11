---
layout: home
title: GPUtw MCP for Windows
hero:
  name: GPUtw MCP
  text: for Windows
  tagline: A portable launcher for the official GPUtw MCP server. One notification-area icon for the connection, your API keys, the GPUtw Skill and the platform status.
  image:
    src: /screenshots/app-icon.png
    alt: GPUtw MCP icon
  actions:
    - theme: brand
      text: Quick start
      link: /guide/getting-started
    - theme: alt
      text: Command line
      link: /reference/cli
infographic:
  heading: How it fits together
  flow:
    - MCP client
    - gputw-mcp.exe --stdio
    - Official GPUtw MCP
  blocks:
    - code: Connection
      title: Starts with your AI tool
      lead: The launcher starts the bundled server when an MCP client connects, and shows one icon for it.
      points:
        - Amber icon while the server starts, green once it has answered MCP initialization
        - Clients in the same Windows session share one icon
        - The last disconnect removes it
      link: /guide/notification-area
      linkText: Notification area
    - code: Keys
      title: Named API keys
      lead: Keys live in Windows Credential Manager, and each connection can pick one by name.
      points:
        - "<code>--stdio --key &lt;name&gt;</code> chooses a key; otherwise the default key"
        - Registration commands name the key and never contain it
        - Reminders 14 days before, 3 days before and on the expiry date
      link: /guide/api-keys
      linkText: API keys
    - code: Platform
      title: GPUtw platform status
      lead: While MCP is connected, the icon's menu shows the platform status and active announcements.
      points:
        - Read when the process takes the icon and every 10 minutes after that
        - A notification for important announcements, a worse status and recovery
        - Sends no key
      link: /guide/notification-area#platform-status-and-announcements
      linkText: Platform status
    - code: Skill
      title: The GPUtw Skill in your projects
      lead: Install the official Skill so Claude Code, Codex and Gemini CLI learn how to use GPUtw.
      points:
        - Updates keep your local changes
        - Pinned projects are skipped by bulk updates
        - An older package never downgrades a newer copy
      link: /guide/skill
      linkText: GPUtw Skill
---

<HomeInfographic />
