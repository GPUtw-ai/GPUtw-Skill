# 보안 참고 사항

- `GPUtw-MCP` 폴더는 본인만 쓸 수 있는 위치에 두세요. 이 폴더를 수정할 수 있는 사람은 런처나 포함된 Node.js를 바꿔치기할 수 있습니다.
- 런처는 공식 MCP를 시작하기 전에 `NODE_OPTIONS`, `NODE_PATH`, `NODE_COMPILE_CACHE`, `NODE_TLS_REJECT_UNAUTHORIZED`를 제거합니다. 자체 인증 기관을 쓰는 네트워크에서는 `NODE_EXTRA_CA_CERTS`를 사용하세요.
- `gputw-mcp.exe`와 `gputw-mcp-cli.exe`는 실행 중에 불러오는 DLL을 System32에서만 찾습니다. API 키가 들어 있는 명령줄 인수는 거부하며, 키는 마지막 4자만 표시합니다.
- Skill 설치는 선택한 프로젝트 안의 `.claude\skills\gputw\`, `.claude\commands\gputw-*.md`, `.agents\skills\gputw\`에만 씁니다. 심볼릭 링크와 정션은 거부하며, 패키지의 각 Skill 파일을 `upstream.json`에 고정된 SHA-256과 대조합니다.

## 키 보관 위치 {#where-keys-are-kept}

이름 있는 키는 파일이 아니라 현재 Windows 계정의 Windows 자격 증명 관리자에 저장됩니다. 등록 명령에는 키 이름만 들어가고 키 자체는 절대 들어가지 않습니다.

사용자 환경 변수 `GPUTW_API_KEY`는 키를 레지스트리에 평문으로 저장하고 실행하는 모든 프로그램에 전달합니다. 대신 이름 있는 키로 가져오세요([API 키](./api-keys#the-gputw-api-key-user-variable) 참고).

## 문제 보고 {#reporting-a-problem}

공유하는 로그에서 API 키와 계정별 데이터를 제거하세요. 버그 보고에 포함할 내용은 [빌드 및 테스트](../reference/build-and-test#contributing)를 참고하세요.
