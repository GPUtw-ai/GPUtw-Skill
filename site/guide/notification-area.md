# Notification area

While an MCP client is connected, GPUtw MCP shows one icon in the Windows notification area. Clients in the same Windows session share one icon, and the last disconnect removes it. If the icon is hidden, expand the notification-area overflow on the taskbar.

<figure class="doc-figure doc-figure--inline">
  <img src="/screenshots/tray-starting.png" alt="Amber indicator">
  <span>Starting</span>
  <img src="/screenshots/tray-connected.png" alt="Green indicator">
  <span>Connected</span>
</figure>

## The menu {#the-menu}

Right-click the icon to open its menu.

<figure class="doc-figure">

![The notification-area menu](/screenshots/en/tray-menu.png)

<figcaption>The notification-area menu</figcaption>
</figure>

| Status or action | Behavior |
| --- | --- |
| Amber indicator | The MCP server is starting. |
| Green indicator | The official server has responded to MCP initialization. |
| **Key: …** | Names the key this connection uses, and flags it when GPUtw rejects it or its expiry date is near. |
| **Manage…** | Opens GPUtw MCP Manager. |
| **Platform status: …** | Shows whether the GPUtw platform is operational, degraded, or disrupted. Opens the status page. |
| **Platform announcements (N)** | Lists active GPUtw platform announcements. Each one opens the status page. |
| **Stop GPUtw MCP** | Stops every local MCP session started by this package and removes the icon. Cloud GPU instances keep running. |
| **Check upstream updates** | Checks the official GitHub and npm versions immediately. |
| **Upstream release notes** | Opens the GPUtw GitHub Releases page. |

Menus and notifications use Traditional Chinese when the Windows display language is Traditional Chinese, and English otherwise.

## Key notifications {#key-notifications}

Notifications report a named key that is missing or rejected, and remind you 14 days before, 3 days before, and on a key's expiry date. A connection whose `--key` names a missing key does not start; a rejected key still lets the connection start, but account tools will not work.

## Platform status and announcements {#platform-status-and-announcements}

The process that owns the icon reads the GPUtw platform status and announcements from `api.gputw.ai` when it takes the icon and every 10 minutes after that. It sends no key and follows no redirects.

- New important announcements, a worse platform status, and a return to normal operation are shown in a notification. Several at once are combined into one.
- Other announcements only appear in the menu.
- Clicking a notification or a menu item opens the status page in Traditional Chinese, Japanese, or English, following the Windows display language.

## Upstream updates {#upstream-updates}

While MCP is connected, the launcher also checks for stable upstream releases in the background, at most once per day per Windows user. See [Upstream updates](../reference/upstream-updates).
