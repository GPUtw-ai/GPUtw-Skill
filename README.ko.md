[![GPUtw MCP for Windows 배너](assets/banner.png)](#빠른-시작)

# GPUtw MCP for Windows

[English](README.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · **한국어**

[![Windows x64](https://img.shields.io/badge/Windows-x64-1769e0?style=flat-square)](#빠른-시작)
[![Rust MSVC](https://img.shields.io/badge/Rust-MSVC-d04a22?style=flat-square&logo=rust&logoColor=white)](#빌드-및-테스트)
[![MCP stdio](https://img.shields.io/badge/MCP-stdio-147d85?style=flat-square)](#구성)
[![GPUtw 공식 저장소](https://img.shields.io/badge/Upstream-GPUtw-2555b3?style=flat-square)](https://github.com/GPUtw-ai/GPUtw-Skill/releases)

GPUtw 공식 MCP 서버를 Windows에서 실행하는 포터블 런처입니다. MCP 클라이언트가 연결하면 Rust로 만든 런처가 서버를 시작합니다. 알림 영역 아이콘 하나로 연결 상태를 확인하고 서버를 종료하거나 공식 릴리스 소식을 확인할 수 있습니다. 배포용 압축 파일에는 공식 서버와 서버 실행에 필요한 Node.js가 들어 있습니다.

## 빠른 시작

1. `GPUtw-MCP-windows-x64.zip`의 압축을 풉니다. 파일을 옮길 때는 `GPUtw-MCP` 폴더 전체를 옮기세요.
2. 압축을 푼 폴더에서 PowerShell을 열고 다음 명령으로 Codex에 런처를 등록합니다.

   ```powershell
   codex mcp add gputw -- (Join-Path $PWD 'gputw-mcp.exe') --stdio
   codex mcp get gputw
   ```

3. Codex를 다시 시작한 뒤 `list-gpus`로 공개 GPU 카탈로그를 조회해 달라고 요청합니다. 다른 stdio MCP 클라이언트에서는 명령을 `gputw-mcp.exe`의 절대 경로로 지정하고, 인수에 `--stdio`를 넣습니다.

### API 키

공개 카탈로그는 API 키 없이 조회할 수 있습니다. 계정 관련 도구를 사용하려면 GPUtw API 키를 이름 있는 키로 저장하세요. `gputw-mcp.exe`를 두 번 클릭해 **GPUtw MCP Manager**를 열고 **Add key…**로 키를 저장한 다음, **Connect to AI tool…**에서 등록 명령을 복사합니다. 명령에는 키 이름만 들어가고 키 자체는 들어가지 않습니다. PowerShell에서는 `gputw-mcp-cli.exe`를 사용합니다.

```powershell
.\gputw-mcp-cli.exe key add school --default
codex mcp add gputw '--' (Join-Path $PWD 'gputw-mcp.exe') --stdio --key school
```

이름 있는 키는 현재 Windows 계정의 자격 증명 관리자에 저장됩니다. 각 연결은 다음 중 처음 찾은 키를 사용합니다. `--key`로 지정한 키(없으면 연결을 시작하지 않음), MCP 클라이언트에서 이 서버에 설정한 `GPUTW_API_KEY`, 기본 키, 사용자 환경 변수 `GPUTW_API_KEY` 순입니다. 어떤 키가 쓰이는지는 `.\gputw-mcp-cli.exe key resolve`로 확인할 수 있습니다. AI 도구가 자격 증명 관리자를 읽을 수 없는 샌드박스에서 런처를 시작한다면 클라이언트에서 이 서버에 `GPUTW_API_KEY`를 설정하세요. 샌드박스는 다른 Windows 계정으로 실행될 수 있으므로 그 안에서 `gputw-mcp-cli.exe key add`를 실행하지 마세요. 키가 해당 계정에 저장됩니다.

사용자 환경 변수 `GPUTW_API_KEY`는 키를 레지스트리에 평문으로 저장하고 실행하는 모든 프로그램에 전달합니다. 관리 창에서 이름 있는 키로 가져올 수 있습니다.

인수 없이 `.\gputw-mcp-cli.exe`를 실행하면 모든 명령이 표시됩니다. `--json`을 붙이면 프로그램이 읽기 쉬운 형식으로 출력합니다.

### GPUtw Skill

패키지에는 `upstream.json`에 고정된 릴리스의 GPUtw 공식 Skill이 들어 있어 AI 어시스턴트가 GPUtw 사용법을 익힙니다. GPUtw MCP Manager의 **Skill** 탭에서 **Install in folder…**를 선택하거나 PowerShell에서 다음과 같이 실행해 프로젝트에 설치합니다.

```powershell
.\gputw-mcp-cli.exe skill install C:\work\my-project
.\gputw-mcp-cli.exe skill status
.\gputw-mcp-cli.exe skill update --all
```

| AI 도구 | 프로젝트 내 위치 |
| --- | --- |
| Claude Code | `.claude\skills\gputw\`. `commands\gputw-*.md`는 `.claude\commands\`에도 복사 |
| Codex, Gemini CLI | `.agents\skills\gputw\` (두 도구가 하나를 공유) |

`--agent claude,codex,gemini`로 AI 도구를 고를 수 있으며 기본값은 세 가지 모두입니다. 각 사본에는 설치한 파일을 기록하는 `.gputw-skill.json`이 있으므로 사본을 Git에 커밋하면 팀원도 같은 방법으로 업데이트할 수 있습니다. 업데이트는 변경하지 않은 파일만 교체합니다. 로컬 변경은 유지하고, 삭제한 파일은 되살리지 않으며, 직접 추가한 파일은 건드리지 않습니다. `skill diff`로 패키지 버전과의 차이를 확인할 수 있고, `--force <파일>` 또는 `--force-all`을 붙일 때만 덮어씁니다. `skill pin`으로 고정한 프로젝트는 `skill update --all`에서 제외됩니다. `.gputw-skill.json`이 없는 폴더(직접 clone한 Skill 등)는 변경하지 않습니다. 새 Skill을 사용하려면 새 패키지로 교체하세요. 오래된 패키지는 새 패키지가 설치한 사본을 다운그레이드하지 않습니다. 그런 프로젝트는 *Newer than package*(패키지보다 새로움)으로 표시되며 `--force-all`을 붙여도 업데이트에서 제외됩니다. 의도적으로 되돌리려면 해당 프로젝트에 `skill update <프로젝트-폴더> --downgrade`를 실행하세요.

## 보안 참고 사항

- `GPUtw-MCP` 폴더는 본인만 쓸 수 있는 위치에 두세요. 이 폴더를 수정할 수 있는 사람은 런처나 포함된 Node.js를 바꿔치기할 수 있습니다.
- 런처는 공식 MCP를 시작하기 전에 `NODE_OPTIONS`, `NODE_PATH`, `NODE_COMPILE_CACHE`, `NODE_TLS_REJECT_UNAUTHORIZED`를 제거합니다. 자체 인증 기관을 쓰는 네트워크에서는 `NODE_EXTRA_CA_CERTS`를 사용하세요.
- `gputw-mcp.exe`와 `gputw-mcp-cli.exe`는 실행 중에 불러오는 DLL을 System32에서만 찾습니다. API 키가 들어 있는 명령줄 인수는 거부하며, 화면에는 키의 마지막 4자만 표시합니다.
- Skill 설치는 선택한 프로젝트 안의 `.claude\skills\gputw\`, `.claude\commands\gputw-*.md`, `.agents\skills\gputw\`에만 씁니다. 심볼릭 링크와 정션은 거부하며, 패키지의 각 Skill 파일을 `upstream.json`에 고정된 SHA-256과 대조합니다.

## 알림 영역

| 상태 또는 메뉴 항목 | 동작 |
| --- | --- |
| 노란색 아이콘 | MCP 서버를 시작하는 중입니다. |
| 초록색 아이콘 | 공식 서버가 MCP 초기화 요청에 응답했습니다. |
| **Key: …** | 이 연결이 사용하는 키를 표시하고, GPUtw가 키를 거부했거나 만료일이 가까우면 함께 알려 줍니다. |
| **Manage…** | GPUtw MCP Manager를 엽니다. |
| **Platform status: …** | GPUtw 플랫폼이 정상인지, 성능이 저하되었는지, 장애가 있는지 보여 줍니다. 클릭하면 상태 페이지가 열립니다. |
| **Platform announcements (N)** | 게시 중인 GPUtw 공지를 보여 줍니다. 항목을 클릭하면 상태 페이지가 열립니다. |
| **Stop GPUtw MCP** | 이 패키지가 시작한 로컬 MCP 세션을 모두 종료하고 아이콘을 제거합니다. 클라우드 GPU 인스턴스는 계속 실행됩니다. |
| **Check upstream updates** | GitHub와 npm에서 공식 버전을 즉시 확인합니다. |
| **Upstream release notes** | GPUtw GitHub Releases 페이지를 엽니다. |

메뉴와 알림은 Windows 표시 언어가 번체 중국어이면 번체 중국어로, 그 밖의 언어에서는 영어로 표시됩니다. 이름 있는 키를 찾을 수 없거나 GPUtw가 키를 거부하면 알림이 표시됩니다. 만료일 14일 전, 3일 전, 당일에도 한 번씩 알립니다.

아이콘을 가진 프로세스는 아이콘을 가져올 때와 그 뒤 10분마다 `api.gputw.ai`에서 GPUtw 플랫폼 상태와 공지를 읽어 옵니다. 키는 보내지 않으며 리디렉션도 따르지 않습니다. 새 중요 공지, 플랫폼 상태 악화, 정상 복구는 알림으로 표시합니다(동시에 여러 건이 있으면 하나의 알림으로 합칩니다). 그 밖의 공지는 메뉴에만 표시됩니다. 알림이나 메뉴 항목을 클릭하면 Windows 표시 언어에 따라 번체 중국어, 일본어, 영어 중 하나로 상태 페이지가 열립니다.

같은 Windows 세션에 있는 클라이언트는 아이콘 하나를 공유합니다. 마지막 연결이 끊기면 아이콘이 사라집니다. 아이콘이 보이지 않으면 작업 표시줄 알림 영역에서 숨겨진 아이콘을 펼치세요.

## 구성

```text
MCP 클라이언트 ── stdio ── Rust 런처 ── stdio ── 공식 GPUtw MCP
                              └── Windows 알림 영역 및 업데이트 알림
```

이 저장소는 Windows 통합과 패키징을 관리합니다. MCP 도구와 API 동작은 GPUtw가 자체 공식 저장소에서 관리합니다. [upstream.json](upstream.json)은 번들에 사용하는 GitHub 릴리스 태그, npm의 MCP 버전, 소스 커밋, 무결성 검증값을 고정합니다. Skill 저장소의 릴리스는 GitHub에, MCP 서버는 npm에 게시되므로 두 버전은 서로 다른 시점에 업데이트될 수 있습니다. [GPUtw MCP 문서](https://gputw.ai/zh-TW/docs/ai-assistant)

## 공식 업데이트

MCP가 연결된 동안 런처는 Windows 사용자별로 하루에 최대 한 번 안정 릴리스를 백그라운드에서 확인합니다. GitHub 릴리스나 npm의 MCP 패키지에 새 버전이 나오면 알림을 표시합니다. 새로운 패키지를 빌드하고 배포할 때까지는 기존에 포함된 서버가 계속 실행됩니다.

두 곳의 공식 버전을 확인하려면 압축을 푼 폴더에서 다음 명령을 실행합니다.

```powershell
& .\gputw-mcp.exe --check-updates | ConvertFrom-Json
```

### 번들 버전 업데이트

1. [공식 GitHub 릴리스 노트](https://github.com/GPUtw-ai/GPUtw-Skill/releases)를 검토하고 번들에 넣을 정확한 태그와 npm 버전을 선택합니다. 소스 저장소를 체크아웃한 폴더에서 해당 조합을 미리 확인합니다. 다음은 현재 고정된 `v1.3.0`과 `1.2.0`을 사용하는 예입니다.

   ```powershell
   .\update-upstream.ps1 -RepoTag v1.3.0 -McpVersion 1.2.0
   ```

2. 출력에 표시된 미리 보기 폴더에서 생성된 `candidate-upstream.json`과 `bundle-imports.txt`를 엽니다. 후보 버전을 적용하기 전에 소스 커밋, 독립 실행용 번들의 가져오기 항목, 번들에 포함된 의존성의 라이선스 고지를 검토합니다.

   ```powershell
   .\update-upstream.ps1 -ReviewedManifest 'path\to\candidate-upstream.json'
   .\package-windows.ps1 -VerifyUpstream
   ```

3. 패키지를 다시 빌드하고 데스크톱 통합 테스트를 실행한 뒤, 고정 버전 정보와 필요한 호환성 변경 사항을 커밋합니다. 사용 중인 패키지를 교체하기 전에 실행 중인 MCP 세션을 종료하세요.

## 빌드 및 테스트

Windows x64, Rust MSVC 툴체인, Windows SDK, PowerShell 7, Windows의 `tar.exe`가 필요합니다. 첫 빌드에서는 지정된 버전의 공식 배포 파일을 다운로드할 수 있어야 합니다.

```powershell
.\package-windows.ps1
cargo test --locked --manifest-path tray/Cargo.toml
python -m unittest discover -s tests -v
```

빌드 결과물은 `gputw-mcp.exe`와 `gputw-mcp-cli.exe`가 들어 있는 `dist/GPUtw-MCP`와 `dist/GPUtw-MCP-windows-x64.zip`입니다. 데스크톱 통합 테스트에는 Python 3.10 이상과, 로그인되어 있고 파일 탐색기가 실행 중인 Windows 세션이 필요합니다. 이 테스트는 MCP 초기화, 알림 영역 아이콘 등록, 여러 클라이언트를 사용한 종료, 재연결과 함께 독립된 테스트 그룹에서 이름 있는 키를 확인합니다.

패키지에는 `upstream.json`에 고정된 Skill 파일이 담긴 `skill\` 폴더도 들어 있습니다. 통합 테스트는 임시 프로젝트에서 Skill 설치, 수정, 업데이트도 확인합니다.

## 기여하기

버그를 보고할 때 런처 버전, 패키지에 포함된 `upstream.json`, Windows 버전, MCP 클라이언트, 재현 절차를 함께 제공하세요. 로그를 공유하기 전에 API 키와 계정별 데이터를 제거하세요. stdio 또는 알림 영역 아이콘을 변경했다면 제출하기 전에 데스크톱 통합 테스트를 실행하세요.

## 라이선스 및 출처 표기

배포 패키지의 `licenses/` 폴더에는 GPUtw MCP, Node.js, 번들 의존성의 라이선스와 고지 사항이 들어 있습니다. 별도로 유지 관리하는 Windows 런처의 라이선스는 아직 정해지지 않았습니다.
