# API 키

공개 카탈로그 조회는 키 없이 작동합니다. 계정 관련 도구를 사용하려면 GPUtw API 키를 **이름 있는 키**로 저장하세요. 이름 있는 키를 사용하면 MCP 클라이언트마다 다른 계정이나 권한 범위를 쓸 수 있고, 교체한 키가 같은 이름으로 이전 키를 대신할 수 있습니다.

## GPUtw MCP Manager에서 키 추가 {#add-a-key-in-gputw-mcp-manager}

`gputw-mcp.exe`를 두 번 클릭해 **GPUtw MCP Manager**를 열고 **Add key…**(키 추가)를 선택합니다. 키를 붙여 넣으세요. 키는 화면에 표시되지 않습니다. 만료일을 지정하거나, 기본 키로 설정하거나, 저장한 뒤 클립보드를 지우도록 할 수 있습니다.

::: info 참고
앱 화면은 영어로 표시됩니다.
:::

<figure class="doc-figure">

![Add key 대화 상자](/screenshots/en/dialog-add-key.png)

<figcaption>Add key(키 추가)</figcaption>
</figure>

저장하면 GPUtw에서 키를 확인합니다. GPUtw가 키를 거부하면(HTTP 401) 돌아가서 수정하거나 그대로 저장할 수 있습니다. GPUtw에 연결할 수 없으면 키는 *Not checked*(확인 안 됨) 상태로 저장됩니다.

**Keys** 탭에는 모든 이름 있는 키가 기본 키 표시, 만료일, 상태, 키의 마지막 4자, 연결에서 사용 중인지 여부와 함께 표시됩니다. **Replace key…**, **Rename…**, **Set as default**, **Remove…**, **Check status**는 선택한 키에 적용됩니다. **Active connections**(활성 연결)에는 현재 연결마다 어떤 키를 사용하는지 표시됩니다.

<figure class="doc-figure">

![이름 있는 키 세 개가 있는 GPUtw MCP Manager의 Keys 탭](/screenshots/en/manager-keys.png)

<figcaption>이름 있는 키와 활성 연결</figcaption>
</figure>

## AI 도구 연결 {#connect-an-ai-tool}

**Connect to AI tool…**(AI 도구에 연결)을 선택하면 Codex용 등록 명령(PowerShell) 또는 JSON 구성을 복사할 수 있습니다. 이름 있는 키나 기본 키(`--key` 없음)를 고르세요. 명령에는 키 이름만 들어가고 키 자체는 절대 들어가지 않습니다.

<figure class="doc-figure">

![Connect to AI tool 대화 상자](/screenshots/en/dialog-connect.png)

<figcaption>Connect to AI tool(AI 도구에 연결)</figcaption>
</figure>

## 명령줄 사용 {#use-the-command-line}

PowerShell에서는 대신 `gputw-mcp-cli.exe`를 사용합니다.

```powershell
.\gputw-mcp-cli.exe key add school --default
codex mcp add gputw '--' (Join-Path $PWD 'gputw-mcp.exe') --stdio --key school
```

`key add`는 입력 내용을 화면에 표시하지 않고 키를 묻습니다. 모든 명령은 [명령줄](../reference/cli)을 참고하세요.

## 연결이 사용하는 키 {#which-key-a-connection-uses}

이름 있는 키는 현재 Windows 계정의 Windows 자격 증명 관리자에 저장됩니다. 각 연결은 다음 중 처음 찾은 키를 사용합니다.

1. `--key`로 지정한 키. 해당 키가 없으면 연결을 시작하지 않습니다.
2. MCP 클라이언트에서 이 서버에 설정한 `GPUTW_API_KEY`.
3. 기본 키.
4. 사용자 환경 변수 `GPUTW_API_KEY`.

어느 것도 없으면 연결은 공개 카탈로그만 조회할 수 있습니다. 어떤 키가 적용되는지 보려면 다음을 실행합니다.

```powershell
.\gputw-mcp-cli.exe key resolve
```

::: warning 샌드박스 안의 AI 도구
AI 도구가 자격 증명 관리자를 읽을 수 없는 샌드박스에서 런처를 시작한다면 대신 클라이언트에서 이 서버에 `GPUTW_API_KEY`를 설정하세요. 샌드박스는 다른 Windows 계정으로 실행될 수 있으므로 그 안에서 `gputw-mcp-cli.exe key add`를 실행하지 마세요. 키가 해당 계정에 저장됩니다.
:::

## 만료일과 상태 {#expiry-dates-and-status}

키에는 만료일, 즉 GPUtw가 그 키를 더 이상 받지 않는 날짜를 지정할 수 있습니다. 알림은 키 만료일 14일 전, 3일 전, 당일에 알려 줍니다. 이름 있는 키를 찾을 수 없거나 거부된 경우에도 알림이 표시됩니다.

| 상태 | 의미 |
| --- | --- |
| Valid | GPUtw가 키를 받아들입니다. |
| Rejected | GPUtw가 현재 키를 거부합니다(HTTP 401). 키가 만료되었거나 폐기되었을 수 있고, 플랫폼에 장애가 있을 수도 있습니다. |
| Missing permission | 키는 작동하지만 권한 범위가 부족합니다(HTTP 403). |
| Past expiry date | 키의 만료일이 지났습니다. |
| Expires in N days / Expires today | 만료일이 가까워졌습니다. |
| Not checked | 아직 키를 확인하지 않았습니다. 예를 들어 GPUtw에 연결할 수 없었던 경우입니다. |

*Rejected*와 *Past expiry date*는 같지 않습니다. GPUtw는 키를 거부하는 이유를 알려 주지 않습니다.

## 사용자 변수 GPUTW_API_KEY {#the-gputw-api-key-user-variable}

사용자 환경 변수 `GPUTW_API_KEY`는 키를 레지스트리에 평문으로 저장하고 실행하는 모든 프로그램에 전달합니다. 이 변수가 설정되어 있으면 관리 창에서 이를 이름 있는 키로 가져온 다음 변수를 삭제하도록 제안합니다. 명령줄에서는 `key import-env`를 사용합니다.

## 키 제거 {#removing-a-key}

키를 제거하면 이 컴퓨터에서만 삭제되며, GPUtw에서는 계속 유효합니다. 키를 비활성화하려면 GPUtw에서 폐기하세요. 키 이름을 바꿨다면 `--key <old-name>`으로 등록한 MCP 클라이언트를 새 이름으로 변경하세요. 그렇지 않으면 다음 연결이 거부됩니다.
