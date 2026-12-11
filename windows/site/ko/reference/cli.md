# 명령줄

패키지에는 두 프로그램이 있습니다.

- `gputw-mcp.exe`는 클라이언트에 MCP를 제공하고 GPUtw MCP Manager를 엽니다.
- `gputw-mcp-cli.exe`는 키와 Skill을 관리하는 콘솔 도구입니다.

압축을 푼 `GPUtw-MCP` 폴더에서 실행하세요.

## gputw-mcp.exe {#gputw-mcp-exe}

```text
gputw-mcp.exe --stdio [--key <name>] | --keys | --version | --check-updates
```

| 사용법 | 동작 |
| --- | --- |
| `--stdio` | stdio로 MCP를 제공합니다. MCP 클라이언트에서 이를 명령으로 사용하세요. |
| `--stdio --key <name>` | 위와 같으며, 이름 있는 키 `<name>`을 사용합니다. 해당 키가 없으면 연결을 시작하지 않습니다. |
| 인수 없음 또는 `--keys` | GPUtw MCP Manager를 엽니다. |
| `--version` | 버전을 출력합니다. |
| `--check-updates` | GitHub와 npm에서 공식 버전을 확인하고 JSON으로 출력합니다. |

API 키 자체를 인수로 절대 전달하지 마세요. 두 프로그램 모두 이를 거부합니다.

## gputw-mcp-cli.exe {#gputw-mcp-cli-exe}

인수 없이 `.\gputw-mcp-cli.exe`를 실행하면 모든 명령이 표시됩니다. `--json`을 붙이면 프로그램이 읽기 쉬운 형식으로 출력합니다.

```text
gputw-mcp-cli [--json] <command>

  key list [--check]
  key add <name> [--expires <yyyy-mm-dd>|never] [--default] [--stdin] [--no-check]
  key rotate <name> [--expires <yyyy-mm-dd>|never] [--default] [--stdin] [--no-check]
  key rename <old-name> <new-name>
  key remove <name> [--yes]
  key default [<name>|--clear]
  key check [<name>|--all]
  key expires <name> <yyyy-mm-dd>|never
  key command [<name>] [--client codex|json]
  key resolve [--key <name>]
  key import-env [--name <name>] [--remove-env] [--no-check]
  skill install <project-folder> [--agent claude,codex,gemini]
  skill update <project-folder> [--force <file>]… [--force-all] [--downgrade]
  skill update --all [--force-all]
  skill status [<project-folder>]
  skill diff <project-folder> [<file>]
  skill pin <project-folder>
  skill unpin <project-folder>
  skill list
  connections
  --version
```

### 키 {#keys}

| 명령 | 동작 |
| --- | --- |
| `key list [--check]` | 이름 있는 키를 나열합니다. 이름, 기본 키 여부, 만료일, 상태, 키 끝자리, 연결에서 사용 중인지 여부를 표시합니다. |
| `key add <name>` | 새 이름 있는 키를 저장합니다. 입력 내용을 화면에 표시하지 않고 키를 묻습니다. `--stdin`을 붙이면 표준 입력에서 읽습니다. `--no-check`를 붙이지 않으면 GPUtw에서 키를 확인하며, 거부된 키는 저장하지 않습니다. |
| `key rotate <name>` | 기존 이름의 키를 교체합니다. 만료일과 확인 기록은 초기화됩니다. |
| `key rename <old-name> <new-name>` | 키 이름을 바꿉니다. `--key <old-name>`으로 등록한 MCP 클라이언트를 변경하세요. |
| `key remove <name> [--yes]` | 이 컴퓨터에서 키를 제거합니다. GPUtw에서는 계속 유효합니다. 대화형 콘솔이 없으면 `--yes`가 필요합니다. |
| `key default [<name>\|--clear]` | 기본 키를 표시하거나 설정하거나 해제합니다. |
| `key check [<name>\|--all]` | GPUtw에서 키를 확인합니다. |
| `key expires <name> <yyyy-mm-dd>\|never` | 키의 만료일을 설정하거나 해제합니다. |
| `key command [<name>] [--client codex\|json]` | Codex용 등록 명령 또는 JSON 구성을 출력합니다. 키 이름만 들어가고 키 자체는 절대 들어가지 않습니다. |
| `key resolve [--key <name>]` | `--stdio`가 어떤 키를 사용할지, 그 키를 어디서 가져오는지 표시합니다. |
| `key import-env` | 사용자 환경 변수 `GPUTW_API_KEY`를 이름 있는 키로 가져옵니다. `--remove-env`를 붙이면 가져온 뒤 변수를 삭제합니다. |

키 이름에는 영문 소문자, 숫자, 밑줄, 하이픈을 사용할 수 있으며, 영문자나 숫자로 시작하고 최대 32자입니다.

### Skill {#skill}

| 명령 | 동작 |
| --- | --- |
| `skill install <project-folder>` | 패키지의 Skill을 설치합니다. `--agent`로 `claude`, `codex`, `gemini` 중에서 고르며, 기본값은 세 가지 모두입니다. |
| `skill update <project-folder>` | 프로젝트 하나를 업데이트합니다. `--force <file>` 또는 `--force-all`을 붙이지 않으면 로컬 변경은 유지됩니다. `--downgrade`는 *Newer than package* 상태의 사본을 이 패키지의 Skill로 되돌립니다. |
| `skill update --all` | 고정되지 않은 모든 프로젝트를 업데이트합니다. `--all`과 함께 쓸 수 있는 옵션은 `--force-all`뿐입니다. |
| `skill status [<project-folder>]` | 프로젝트 폴더, AI 도구, 버전, 상태를 표시합니다. |
| `skill diff <project-folder> [<file>]` | 패키지 버전과 비교한 로컬 변경 사항을 표시합니다. |
| `skill pin` / `skill unpin` | `skill update --all`에서 프로젝트를 건너뛰게 하거나, 다시 포함시킵니다. |
| `skill list` | Skill이 설치된 프로젝트를 나열합니다. |

### 연결 {#connections}

`connections`는 활성 연결을 나열합니다. 프로세스 ID, 클라이언트, 키, 키를 가져온 위치, 연결이 시작된 시각을 표시합니다.
