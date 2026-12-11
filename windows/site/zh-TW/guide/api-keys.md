# API 金鑰

公開目錄可免金鑰查詢。使用帳號專用工具前，請把 GPUtw 金鑰存成 **具名金鑰**。具名金鑰讓不同的 MCP 用戶端使用不同的帳號或權限範圍；更換過的金鑰也能沿用同一個名稱取代舊金鑰。

## 在「GPUtw MCP 管理」新增金鑰 {#add-a-key-in-gputw-mcp-manager}

點兩下 `gputw-mcp.exe` 開啟 **「GPUtw MCP 管理」**，選擇 **「新增金鑰…」**。貼上金鑰；金鑰不會顯示在畫面上。你可以為它設定到期日、設為預設金鑰，並在儲存後清除剪貼簿。

<figure class="doc-figure">

![「新增金鑰」對話方塊](/screenshots/zh-TW/dialog-add-key.png)

<figcaption>新增金鑰</figcaption>
</figure>

儲存時會向 GPUtw 檢查這支金鑰。若 GPUtw 拒絕（HTTP 401），你可以返回修改，或仍要儲存。若無法連線 GPUtw，金鑰會以 *未檢查* 狀態儲存。

「金鑰」分頁列出每支具名金鑰的預設標記、到期日、狀態、金鑰最後 4 碼，以及是否有連線正在使用。**「更換金鑰…」**、**「重新命名…」**、**「設為預設」**、**「移除…」** 與 **「檢查狀態」** 作用於選取的金鑰。**「使用中的連線」** 顯示每個進行中的連線使用哪一支金鑰。

<figure class="doc-figure">

![「GPUtw MCP 管理」的「金鑰」分頁，有三支具名金鑰](/screenshots/zh-TW/manager-keys.png)

<figcaption>具名金鑰與使用中的連線</figcaption>
</figure>

## 連接 AI 工具 {#connect-an-ai-tool}

選擇 **「連接到 AI 工具…」**，複製 Codex（PowerShell）的登錄指令或 JSON 設定。選擇一支具名金鑰，或選預設金鑰（不加 `--key`）。指令只寫金鑰名稱，一律不含金鑰本身。

<figure class="doc-figure">

![「連接到 AI 工具」對話方塊](/screenshots/zh-TW/dialog-connect.png)

<figcaption>連接到 AI 工具</figcaption>
</figure>

## 使用命令列 {#use-the-command-line}

在 PowerShell 中，也可以改用 `gputw-mcp-cli.exe`：

```powershell
.\gputw-mcp-cli.exe key add school --default
codex mcp add gputw '--' (Join-Path $PWD 'gputw-mcp.exe') --stdio --key school
```

`key add` 會要求輸入金鑰，且不在畫面上顯示。所有指令請參閱[命令列](../reference/cli)。

## 連線使用哪一支金鑰 {#which-key-a-connection-uses}

具名金鑰存放在目前 Windows 帳號的 Windows 認證管理員。每個連線依序採用下列第一個存在的金鑰：

1. `--key` 指定的金鑰。找不到該金鑰時，連線會拒絕啟動。
2. MCP 用戶端為這個伺服器設定的 `GPUTW_API_KEY`。
3. 預設金鑰。
4. 使用者環境變數 `GPUTW_API_KEY`。

以上都沒有時，連線只能查詢公開目錄。執行以下命令可查看目前會採用哪一個：

```powershell
.\gputw-mcp-cli.exe key resolve
```

::: warning 沙箱中的 AI 工具
若 AI 工具在無法讀取認證管理員的沙箱中啟動本程式，請改在用戶端為這個伺服器設定 `GPUTW_API_KEY`。沙箱可能以另一個 Windows 帳號執行，所以請不要在沙箱中執行 `gputw-mcp-cli.exe key add`；金鑰會存進那個帳號。
:::

## 到期日與狀態 {#expiry-dates-and-status}

金鑰可以設定到期日，也就是 GPUtw 停止接受這支金鑰的日期。通知會在金鑰到期日前 14 天、3 天與當天提醒你。具名金鑰找不到或金鑰無效時，也會以通知告知。

| 狀態 | 意義 |
| --- | --- |
| 有效 | GPUtw 接受這支金鑰。 |
| 金鑰無效 | GPUtw 目前拒絕這支金鑰（HTTP 401）。可能已過期、被撤銷，或平台暫時異常。 |
| 權限不足 | 金鑰可以使用，但缺少某項權限範圍（HTTP 403）。 |
| 已過到期日 | 金鑰的到期日已過。 |
| N 天後到期 / 今天到期 | 到期日將近。 |
| 未檢查 | 尚未檢查這支金鑰，例如因為無法連線 GPUtw。 |

*金鑰無效* 不等於 *已過到期日*：GPUtw 不會說明拒絕金鑰的原因。

## 使用者環境變數 GPUTW_API_KEY {#the-gputw-api-key-user-variable}

使用者環境變數 `GPUTW_API_KEY` 會把金鑰以明文存放在登錄檔，並傳給你啟動的每個程式。設定了這個變數時，管理視窗會提供匯入為具名金鑰的選項，接著詢問是否刪除這個變數。在命令列中請使用 `key import-env`。

## 移除金鑰 {#removing-a-key}

移除金鑰只會把它從這台電腦刪除；它在 GPUtw 上仍然有效。要停用金鑰，請到 GPUtw 撤銷。若重新命名金鑰，請把以 `--key <old-name>` 登錄的 MCP 用戶端改成新名稱，否則它們下次連線會被拒絕。
