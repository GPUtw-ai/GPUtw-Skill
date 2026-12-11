---
layout: home
title: GPUtw MCP for Windows
hero:
  name: GPUtw MCP
  text: for Windows
  tagline: GPUtw 공식 MCP 서버용 포터블 런처입니다. 알림 영역 아이콘 하나로 연결, API 키, GPUtw Skill, 플랫폼 상태를 관리합니다.
  image:
    src: /screenshots/app-icon.png
    alt: GPUtw MCP 아이콘
  actions:
    - theme: brand
      text: 빠른 시작
      link: /ko/guide/getting-started
    - theme: alt
      text: 명령줄
      link: /ko/reference/cli
infographic:
  heading: 전체 구성
  flow:
    - MCP 클라이언트
    - gputw-mcp.exe --stdio
    - 공식 GPUtw MCP
  blocks:
    - code: Connection
      title: AI 도구와 함께 시작
      lead: MCP 클라이언트가 연결하면 런처가 번들된 서버를 시작하고, 이를 아이콘 하나로 표시합니다.
      points:
        - 서버가 시작되는 동안에는 노란색 아이콘, MCP 초기화에 응답하면 초록색 아이콘
        - 같은 Windows 세션의 클라이언트는 아이콘 하나를 공유
        - 마지막 연결이 끊기면 아이콘이 사라짐
      link: /ko/guide/notification-area
      linkText: 알림 영역
    - code: Keys
      title: 이름 있는 API 키
      lead: 키는 Windows 자격 증명 관리자에 저장되며, 각 연결은 이름으로 키를 고를 수 있습니다.
      points:
        - "<code>--stdio --key &lt;name&gt;</code>로 키를 선택하고, 지정하지 않으면 기본 키를 사용"
        - 등록 명령에는 키 이름만 들어가고 키 자체는 절대 들어가지 않음
        - 만료일 14일 전, 3일 전, 당일에 알림
      link: /ko/guide/api-keys
      linkText: API 키
    - code: Platform
      title: GPUtw 플랫폼 상태
      lead: MCP가 연결된 동안 아이콘 메뉴에 플랫폼 상태와 게시 중인 공지가 표시됩니다.
      points:
        - 프로세스가 아이콘을 가져올 때와 그 뒤 10분마다 읽어 옴
        - 중요 공지, 상태 악화, 복구 시 알림 표시
        - 키를 보내지 않음
      link: /ko/guide/notification-area#platform-status-and-announcements
      linkText: 플랫폼 상태
    - code: Skill
      title: 프로젝트에 GPUtw Skill 설치
      lead: 공식 Skill을 설치하면 Claude Code, Codex, Gemini CLI가 GPUtw 사용법을 익힙니다.
      points:
        - 업데이트해도 로컬 변경은 유지
        - 고정한 프로젝트는 일괄 업데이트에서 제외
        - 오래된 패키지는 더 새로운 사본을 절대 다운그레이드하지 않음
      link: /ko/guide/skill
      linkText: GPUtw Skill
---

<HomeInfographic />
