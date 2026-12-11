# 알림 영역

MCP 클라이언트가 연결되어 있는 동안 GPUtw MCP는 Windows 알림 영역에 아이콘 하나를 표시합니다. 같은 Windows 세션에 있는 클라이언트는 아이콘 하나를 공유하며, 마지막 연결이 끊기면 아이콘이 사라집니다. 아이콘이 보이지 않으면 작업 표시줄 알림 영역에서 숨겨진 아이콘을 펼치세요.

::: info 참고
앱 화면은 영어로 표시됩니다.
:::

<figure class="doc-figure doc-figure--inline">
  <img src="/screenshots/tray-starting.png" alt="노란색 아이콘">
  <span>시작 중</span>
  <img src="/screenshots/tray-connected.png" alt="초록색 아이콘">
  <span>연결됨</span>
</figure>

## 메뉴 {#the-menu}

아이콘을 마우스 오른쪽 단추로 클릭하면 메뉴가 열립니다.

<figure class="doc-figure">

![알림 영역 메뉴](/screenshots/en/tray-menu.png)

<figcaption>알림 영역 메뉴</figcaption>
</figure>

| 상태 또는 메뉴 항목 | 동작 |
| --- | --- |
| 노란색 아이콘 | MCP 서버를 시작하는 중입니다. |
| 초록색 아이콘 | 공식 서버가 MCP 초기화 요청에 응답했습니다. |
| **Key: …** | 이 연결이 사용하는 키를 표시하고, GPUtw가 키를 거부했거나 만료일이 가까우면 함께 알려 줍니다. |
| **Manage…** | GPUtw MCP Manager를 엽니다. |
| **Platform status: …** | GPUtw 플랫폼이 정상인지, 성능이 저하되었는지, 장애가 있는지 보여 줍니다. 상태 페이지를 엽니다. |
| **Platform announcements (N)** | 게시 중인 GPUtw 플랫폼 공지를 나열합니다. 각 항목은 상태 페이지를 엽니다. |
| **Stop GPUtw MCP** | 이 패키지가 시작한 로컬 MCP 세션을 모두 종료하고 아이콘을 제거합니다. 클라우드 GPU 인스턴스는 계속 실행됩니다. |
| **Check upstream updates** | GitHub와 npm에서 공식 버전을 즉시 확인합니다. |
| **Upstream release notes** | GPUtw GitHub Releases 페이지를 엽니다. |

메뉴와 알림은 Windows 표시 언어가 번체 중국어이면 번체 중국어로, 그 밖의 언어에서는 영어로 표시됩니다.

## 키 알림 {#key-notifications}

이름 있는 키를 찾을 수 없거나 거부되면 알림이 표시되며, 키 만료일 14일 전, 3일 전, 당일에도 알려 줍니다. `--key`로 지정한 키가 없는 연결은 시작되지 않습니다. 거부된 키로는 연결은 시작되지만 계정 관련 도구가 작동하지 않습니다.

## 플랫폼 상태와 공지 {#platform-status-and-announcements}

아이콘을 가진 프로세스는 아이콘을 가져올 때와 그 뒤 10분마다 `api.gputw.ai`에서 GPUtw 플랫폼 상태와 공지를 읽어 옵니다. 키는 보내지 않으며 리디렉션도 따르지 않습니다.

- 새 중요 공지, 플랫폼 상태 악화, 정상 운영 복구는 알림으로 표시됩니다. 동시에 여러 건이 있으면 하나로 합칩니다.
- 그 밖의 공지는 메뉴에만 표시됩니다.
- 알림이나 메뉴 항목을 클릭하면 Windows 표시 언어에 따라 번체 중국어, 일본어, 영어 중 하나로 상태 페이지가 열립니다.

## 공식 업데이트 {#upstream-updates}

MCP가 연결된 동안 런처는 Windows 사용자별로 하루에 최대 한 번 공식 안정 릴리스도 백그라운드에서 확인합니다. [공식 업데이트](../reference/upstream-updates)를 참고하세요.
