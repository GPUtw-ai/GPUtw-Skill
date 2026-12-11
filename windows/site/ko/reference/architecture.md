# 구성

```text
MCP client ── stdio ── Rust launcher ── stdio ── Official GPUtw MCP
                            └── Windows tray and update notifications
```

MCP 클라이언트가 `gputw-mcp.exe --stdio`를 시작합니다. Rust 런처는 해당 연결에 사용할 API 키를 결정하고, 번들된 Node.js 런타임에서 GPUtw 공식 MCP 서버를 시작한 다음, stdio를 통해 둘 사이에서 MCP 메시지를 전달합니다. 같은 런처가 Windows 세션의 모든 클라이언트를 위한 알림 영역 아이콘을 관리합니다.

## 이 저장소가 관리하는 범위 {#what-this-repository-maintains}

이 저장소는 Windows 통합과 패키징을 관리합니다. MCP 도구와 API 동작은 GPUtw가 자체 저장소에서 관리합니다.

[`upstream.json`](https://github.com/CXPhoenix/gputw-mcp-windows/blob/main/upstream.json)은 번들에 사용하는 공식 GitHub 릴리스 태그, npm의 MCP 버전, 소스 커밋, 무결성 검증값을 고정합니다. Skill 저장소의 릴리스는 GitHub에, MCP 서버는 npm에 게시되므로 두 버전 번호는 서로 독립적으로 올라갈 수 있습니다.

MCP 도구 자체는 [GPUtw MCP 문서](https://gputw.ai/zh-TW/docs/ai-assistant)를 참고하세요.

## 패키지 {#the-package}

빌드 결과물은 `gputw-mcp.exe`와 `gputw-mcp-cli.exe`가 들어 있는 `dist/GPUtw-MCP`와 `dist/GPUtw-MCP-windows-x64.zip`입니다. 패키지에는 다음도 들어 있습니다.

- GPUtw 공식 MCP 서버와 서버가 사용하는 Node.js 런타임
- `skill\`: `upstream.json`에 고정된 Skill 파일
- `licenses\`: GPUtw MCP, Node.js, 번들 의존성의 라이선스와 고지 사항
