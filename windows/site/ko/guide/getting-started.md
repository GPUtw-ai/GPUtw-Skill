# 빠른 시작

GPUtw MCP for Windows는 GPUtw 공식 MCP 서버용 포터블 런처입니다. MCP 클라이언트가 연결하면 Rust로 만든 런처가 서버를 시작하고, 알림 영역 아이콘 하나로 상태를 확인하고 서버를 종료하거나 공식 릴리스를 확인할 수 있게 합니다. 압축 파일에는 공식 서버와 서버가 사용하는 Node.js 런타임이 들어 있으므로 따로 설치할 것이 없습니다.

## 설치 {#install}

1. GitHub의 최신 릴리스에서 `GPUtw-MCP-windows-x64.zip`을 다운로드합니다. 이 사이트 상단의 **Download** 메뉴에서 연결됩니다.
2. 압축을 풀고 `GPUtw-MCP` 폴더 전체를 함께 유지합니다. 본인만 쓸 수 있는 위치에 두세요([보안 참고 사항](./security) 참고).

::: warning 임시 폴더에서 실행하지 마세요
ZIP 파일 안에서 바로 또는 임시 폴더에서 런처를 실행하면 GPUtw MCP Manager가 경고를 표시하고 등록 명령을 복사할 수 없게 합니다. 먼저 폴더 전체를 영구적인 위치에 압축 해제하세요.
:::

## AI 도구에 등록 {#register-with-your-ai-tool}

압축을 푼 폴더에서 PowerShell을 열고 다음 명령으로 Codex에 런처를 등록합니다.

```powershell
codex mcp add gputw -- (Join-Path $PWD 'gputw-mcp.exe') --stdio
codex mcp get gputw
```

Codex를 다시 시작한 뒤 `list-gpus`로 공개 GPU 카탈로그를 조회해 달라고 요청합니다.

다른 stdio MCP 클라이언트에서는 명령을 `gputw-mcp.exe`의 절대 경로로 지정하고, 인수에 `--stdio`를 넣습니다.

## GPUtw MCP Manager 열기 {#open-gputw-mcp-manager}

`gputw-mcp.exe`를 두 번 클릭하면 **GPUtw MCP Manager**가 열립니다. **Keys** 탭에서는 API 키와 그 키를 사용 중인 연결을 관리하고, **Skill** 탭에서는 프로젝트에 GPUtw Skill을 설치합니다.

::: info 참고
앱 화면은 영어로 표시됩니다.
:::

<figure class="doc-figure">

![GPUtw MCP Manager의 Keys 탭](/screenshots/en/manager-keys.png)

<figcaption>GPUtw MCP Manager의 Keys 탭</figcaption>
</figure>

관리 창이 처음 단계를 안내합니다.

1. **키 추가**: **Add key…**를 클릭하고 GPUtw에서 만든 키를 붙여 넣습니다.
2. **AI 도구에 연결**: **Connect to AI tool…**을 클릭하고 PowerShell에서 등록 명령을 실행합니다.
3. **사용해 보기**: AI 도구를 다시 열고 GPUtw 인스턴스 목록을 보여 달라고 요청합니다.

공개 카탈로그 조회는 키 없이 작동합니다. 계정 관련 도구에는 키가 필요합니다. [API 키](./api-keys)를 참고하세요.

## 다음 단계 {#next-steps}

- [API 키](./api-keys): 이름 있는 키, 기본 키, 연결이 어떤 키를 사용하는지 설명합니다.
- [GPUtw Skill](./skill): AI 어시스턴트에 GPUtw 사용법을 가르칩니다.
- [알림 영역](./notification-area): 아이콘과 메뉴에 표시되는 내용을 설명합니다.
