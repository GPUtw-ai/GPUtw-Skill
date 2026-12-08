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

공개 카탈로그는 API 키 없이 조회할 수 있습니다. 계정 관련 도구를 사용하려면 MCP 클라이언트 설정에서 이 서버에 `GPUTW_API_KEY`를 지정한 뒤 클라이언트를 다시 여세요. 이렇게 하면 런처만 키를 받습니다.

```powershell
codex mcp add gputw --env GPUTW_API_KEY=내-키 -- (Join-Path $PWD 'gputw-mcp.exe') --stdio
```

런처는 Windows 사용자 환경 변수 `GPUTW_API_KEY`도 읽습니다. 이 방식은 키를 레지스트리에 평문으로 저장하고 실행하는 모든 프로그램에 전달하므로, 클라이언트에서 서버별 환경 변수를 설정할 수 없을 때만 사용하세요.

## 보안 참고 사항

- `GPUtw-MCP` 폴더는 본인만 쓸 수 있는 위치에 두세요. 이 폴더를 수정할 수 있는 사람은 런처나 포함된 Node.js를 바꿔치기할 수 있습니다.
- 런처는 공식 MCP를 시작하기 전에 `NODE_OPTIONS`, `NODE_PATH`, `NODE_COMPILE_CACHE`, `NODE_TLS_REJECT_UNAUTHORIZED`를 제거합니다. 자체 인증 기관을 쓰는 네트워크에서는 `NODE_EXTRA_CA_CERTS`를 사용하세요.

## 알림 영역

| 상태 또는 메뉴 항목 | 동작 |
| --- | --- |
| 노란색 아이콘 | MCP 서버를 시작하는 중입니다. |
| 초록색 아이콘 | 공식 서버가 MCP 초기화 요청에 응답했습니다. |
| **關閉 GPUtw MCP**(GPUtw MCP 종료) | 이 패키지가 시작한 로컬 MCP 세션을 모두 종료하고 아이콘을 제거합니다. 클라우드 GPU 인스턴스는 계속 실행됩니다. |
| **檢查官方更新**(공식 업데이트 확인) | GitHub와 npm에서 공식 버전을 즉시 확인합니다. |
| **官方發行紀錄**(공식 릴리스 노트) | GPUtw GitHub Releases 페이지를 엽니다. |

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

빌드 결과물은 `dist/GPUtw-MCP`와 `dist/GPUtw-MCP-windows-x64.zip`입니다. 데스크톱 통합 테스트에는 Python 3.10 이상과 파일 탐색기가 실행 중인 Windows 세션이 필요합니다. 이 테스트는 MCP 초기화, 알림 영역 아이콘 등록, 여러 클라이언트를 사용한 종료, 재연결을 확인합니다.

## 기여하기

버그를 보고할 때 런처 버전, 패키지에 포함된 `upstream.json`, Windows 버전, MCP 클라이언트, 재현 절차를 함께 제공하세요. 로그를 공유하기 전에 API 키와 계정별 데이터를 제거하세요. stdio 또는 알림 영역 아이콘을 변경했다면 제출하기 전에 데스크톱 통합 테스트를 실행하세요.

## 라이선스 및 출처 표기

배포 패키지의 `licenses/` 폴더에는 GPUtw MCP, Node.js, 번들 의존성의 라이선스와 고지 사항이 들어 있습니다. 별도로 유지 관리하는 Windows 런처의 라이선스는 아직 정해지지 않았습니다.
