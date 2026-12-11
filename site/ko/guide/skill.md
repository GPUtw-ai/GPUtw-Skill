# GPUtw Skill

패키지에는 `upstream.json`에 고정된 릴리스의 GPUtw 공식 Skill이 들어 있습니다. Skill은 AI 어시스턴트에 GPUtw 사용법을 가르치는 GPUtw의 지식 묶음입니다. GPUtw MCP는 이를 프로젝트 폴더에 설치하고 그 사본을 최신 상태로 유지합니다.

## GPUtw MCP Manager에서 설치 {#install-from-gputw-mcp-manager}

GPUtw MCP Manager의 **Skill** 탭을 열고 **Install in folder…**(폴더에 설치)를 선택합니다. 프로젝트 폴더를 고른 다음, Skill을 받을 AI 도구를 고릅니다.

::: info 참고
앱 화면은 영어로 표시됩니다.
:::

<figure class="doc-figure">

![GPUtw MCP Manager의 Skill 탭](/screenshots/en/manager-skill.png)

<figcaption>GPUtw MCP Manager의 Skill 탭</figcaption>
</figure>

목록에는 프로젝트 폴더마다 AI 도구, Skill 버전, 상태가 표시됩니다. **Update**, **Update all**, **Pin** / **Unpin**, **Open folder**는 선택한 프로젝트에 적용됩니다.

| 상태 | 의미 |
| --- | --- |
| Up to date | 사본이 패키지의 Skill과 일치합니다. |
| Update available | 패키지에 사본보다 새로운 Skill이 있습니다. |
| Local changes | 일부 파일이 GPUtw MCP가 설치한 내용과 다릅니다. 업데이트해도 유지됩니다. |
| Pinned | `Update all`과 `skill update --all`에서 이 프로젝트를 건너뜁니다. |
| Newer than package | 더 새로운 패키지가 이 사본을 설치했습니다. 업데이트는 이 사본을 건드리지 않습니다. |

## PowerShell에서 설치 {#install-from-powershell}

```powershell
.\gputw-mcp-cli.exe skill install C:\work\my-project
.\gputw-mcp-cli.exe skill status
.\gputw-mcp-cli.exe skill update --all
```

`--agent claude,codex,gemini`로 AI 도구를 고를 수 있으며, 기본값은 세 가지 모두입니다.

## Skill 설치 위치 {#where-the-skill-goes}

| AI 도구 | 프로젝트 내 위치 |
| --- | --- |
| Claude Code | `.claude\skills\gputw\`. `commands\gputw-*.md`는 `.claude\commands\`에도 복사 |
| Codex, Gemini CLI | `.agents\skills\gputw\` (두 도구가 하나를 공유) |

각 사본에는 설치한 내용을 기록하는 `.gputw-skill.json` 파일이 있으므로, 사본을 커밋하면 팀원도 같은 방법으로 업데이트할 수 있습니다.

## 업데이트해도 변경 사항은 유지 {#updates-keep-your-changes}

업데이트는 변경하지 않은 파일만 교체합니다.

- 로컬 변경은 유지합니다.
- 삭제한 파일은 되살리지 않습니다.
- 직접 추가한 파일은 절대 건드리지 않습니다.

`skill diff`로 패키지 버전과 비교한 변경 사항을 확인할 수 있고, `--force <file>` 또는 `--force-all`을 붙이면 덮어씁니다. `skill pin`으로 고정한 프로젝트는 `skill update --all`에서 건너뜁니다.

::: tip 직접 clone한 Skill은 안전합니다
직접 clone한 Skill처럼 `.gputw-skill.json`이 없는 폴더는 절대 변경하지 않습니다.
:::

## Newer than package {#newer-than-package}

새 Skill을 사용하려면 새 패키지를 설치하세요. 오래된 패키지는 새 패키지가 설치한 사본을 절대 다운그레이드하지 않습니다. 그런 프로젝트는 **Newer than package**(패키지보다 새로움)로 표시되며, `--force-all`을 붙여도 업데이트에서 제외됩니다. 의도적으로 되돌리려면 해당 프로젝트 하나에 다음을 실행하세요.

```powershell
.\gputw-mcp-cli.exe skill update C:\work\my-project --downgrade
```
