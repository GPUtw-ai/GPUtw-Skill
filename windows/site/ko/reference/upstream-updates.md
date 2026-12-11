# 공식 업데이트

MCP가 연결된 동안 런처는 Windows 사용자별로 하루에 최대 한 번 안정 릴리스를 백그라운드에서 확인합니다. GitHub 릴리스나 npm의 MCP 패키지에 새 버전이 나오면 알림을 표시합니다. 업데이트된 압축 파일을 빌드하고 배포할 때까지는 패키지에 포함된 서버가 계속 실행됩니다.

두 곳의 공식 버전을 확인하려면 압축을 푼 폴더에서 다음 명령을 실행합니다.

```powershell
& .\gputw-mcp.exe --check-updates | ConvertFrom-Json
```

알림 영역 메뉴에도 **Check upstream updates**와 **Upstream release notes**가 있습니다.

## 번들 버전 업데이트 {#update-the-bundled-release}

1. [공식 GitHub 릴리스 노트](https://github.com/GPUtw-ai/GPUtw-Skill/releases)를 검토하고 번들에 넣을 정확한 태그와 npm 버전을 선택합니다. 소스 저장소를 체크아웃한 폴더에서 해당 조합을 미리 확인합니다. 다음은 현재 고정된 `v1.3.0`과 `1.2.0`을 사용하는 예입니다.

   ```powershell
   .\update-upstream.ps1 -RepoTag v1.3.0 -McpVersion 1.2.0
   ```

2. 출력에 표시된 미리 보기 폴더에서 생성된 `candidate-upstream.json`과 `bundle-imports.txt`를 엽니다. 후보 버전을 적용하기 전에 소스 커밋, 독립 실행용 번들의 가져오기 항목, 번들에 포함된 의존성의 고지 사항을 검토합니다.

   ```powershell
   .\update-upstream.ps1 -ReviewedManifest 'path\to\candidate-upstream.json'
   .\package-windows.ps1 -VerifyUpstream
   ```

3. 다시 빌드하고 데스크톱 통합 테스트를 실행한 뒤, 고정 버전 정보와 필요한 호환성 변경 사항을 커밋합니다. 설치된 번들을 교체하기 전에 실행 중인 MCP 세션을 종료하세요.
