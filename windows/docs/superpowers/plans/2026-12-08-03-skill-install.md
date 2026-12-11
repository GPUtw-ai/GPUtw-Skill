# 第 3 期：Skill 安裝 實作計畫

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 依設計規格第 5 節，把 `upstream.json` 固定版本的 GPUtw **Skill** 打包進套件的 `skill\` 資料夾，並提供 `gputw-mcp-cli skill …` 指令與「GPUtw MCP 管理」的「Skill」分頁，把 **Skill 副本** 安裝到專案、逐檔更新（保留**本地修改**）、**釘選**與列出專案。

**Architecture:** 打包端由 `update-upstream.ps1` 從 GitHub tree 列出 Skill 檔案並記錄 SHA-256，`package-windows.ps1` 依雜湊下載並驗證後放進 `skill\`。執行端在 `tray/src/skill/` 分層：`bundle`（編譯時嵌入的 Skill 清單與雜湊驗證）、`layout`（安裝位置與受管路徑規則）、`marker`（`.gputw-skill.json`）、`plan`（純邏輯的逐檔更新決策）、`files`（只在專案資料夾內讀寫、拒絕連結與 junction）、`projects`（`skill-projects.json`）、`diff`（本地修改差異）、`engine`（組合以上的 `SkillService`）。CLI 與管理視窗只呼叫 `SkillService`。檔案系統根目錄（套件 `skill` 資料夾、專案資料夾、`DataDir`）都由呼叫端傳入，所以單元測試全部在暫存資料夾中進行。

**Tech Stack:** Rust 2021（工具鏈 1.91.0 MSVC）、`windows-sys` 0.61.2、`serde_json` 1、PowerShell 7（打包）、Python 3.10+ `unittest`（整合測試）。

## Global Constraints

- 設計規格 `docs/superpowers/specs/2026-12-08-keys-status-skill-design.md` 的決定一律照做，不重新討論。本計畫實作第 5 節（Skill 安裝）與第 6 節中 Skill 相關的安全規則。
- 用詞依 `GLOSSARY.md`：**Skill**（不用技能包、plugin）、**Skill 副本**（只指本程式安裝、有標記檔的副本；使用者自己 clone 的不是）、**本地修改**（不用「衝突」）、**釘選**（不用鎖定、凍結）。
- 第 1 期計畫 `docs/superpowers/plans/2026-12-08-01-keys-foundation.md` 已全部完成。本計畫直接使用它的 `DataDir`、`TestDir`、`text::{t, fill, Text, EN}`、`win::{wide, message_box}`、CLI 架構（`Context`、`Report`、`Failure`、`Exit`、`parse`、`Harness`）與管理視窗（`gui::form`、`gui::dialogs::ok_cancel`、`gui::list`、`gui::busy`、`gui::manager`）。
- Rust edition 2021；工具鏈 `1.91.0-x86_64-pc-windows-msvc`。
- 不新增任何 crate。只用 `windows-sys = "0.61.2"`（本計畫新增 feature `Win32_System_Com`、`Win32_UI_Shell_Common`）與 `serde_json = "1"`。SHA-256 以 Rust 自行實作（FIPS 180-4），不載入其他 DLL。`Cargo.lock` 不可變動（每個 cargo 指令都帶 `--locked`）。
- 每個任務結束前，以下三個指令都必須通過（從 repo 根目錄執行）：
  - `cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all -- --check`
  - `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml`
  - `cargo +1.91.0 clippy --locked --manifest-path tray/Cargo.toml --all-targets -- -D warnings`
- 文件與說明文字用台灣繁體中文；程式碼、識別字、指令用英文。介面字串全部加在 `tray/src/text.rs` 的 `texts!` 巨集呼叫最後，格式 `欄位: "繁中", "English";`，兩種語言的 `{佔位符}` 必須相同。
- Skill 內容：只收錄 `SKILL.md`、`LICENSE`、`guides/`、`references/`、`scripts/`、`commands/`；不收錄 `mcp/`、`.github/`、`.claude-plugin/`、`.agents/plugins/`。來源是 `upstream.json` 的 `repoCommit`（40 碼 commit），網址一律由 commit 組成（`https://raw.githubusercontent.com/GPUtw-ai/GPUtw-Skill/<commit>/…`），每個檔案以 SHA-256 驗證。
- 安裝位置：`claude` → `<專案>/.claude/skills/gputw/`，另把 `commands/gputw-*.md` 複製到 `<專案>/.claude/commands/`；`codex`、`gemini` → `<專案>/.agents/skills/gputw/`（共用一份）。預設三者全選。
- 標記檔：每個 Skill 副本資料夾裡的 `.gputw-skill.json`，記錄 schema 版本、Skill 版本與 commit、AI 工具、每個受管檔案「安裝時的 SHA-256」（內容雜湊：CRLF 一律視同 LF 再計算，讓 Git `core.autocrlf` 轉換過的副本不會被當成本地修改）；`.claude/commands/` 的檔案記在 `.claude/skills/gputw/.gputw-skill.json`。沒有標記檔的資料夾完全不碰；目的地已存在但沒有標記檔時拒絕安裝。標記檔的版本只在更新成功後改寫；寫入中途失敗時，標記檔只記錄已完成的檔案、版本維持原狀，讓下次 `skill update` 補完。「可更新」只在套件內 Skill 的版本較新時成立，較舊的套件不會把較新的副本降版（`--force-all` 除外）。
- 逐檔更新：與安裝時相同 → 更新；本地修改 → 保留並列入報告；已被刪除 → 不放回；新版已移除且本機未修改 → 刪除；新版已移除但本機已修改 → 保留；使用者自行新增的檔案 → 永遠不碰。`--force <檔案>` 或 `--force-all` 才覆蓋本地修改。
- `skill-projects.json` 放在 `DataDir`（`%LOCALAPPDATA%\GPUtw-MCP\`，測試群組為其子資料夾），寫入暫存檔再改名。清單中資料夾不存在或標記檔消失時靜默移除。釘選的專案在 `skill update --all` 與管理視窗中不標示「可更新」，只有指定該專案的更新會動它。
- 安全規則：只寫入上述位置；路徑必須在專案資料夾之內；拒絕符號連結與 junction（name-surrogate reparse point，即 `symlink_metadata(...).file_type().is_symlink()`；OneDrive 雲端檔案預留位置等其他 reparse point 不算連結）；標記檔來自專案，裡面的路徑一律重新驗證；套件內 Skill 檔案讀取時比對編譯時嵌入的 SHA-256；保留第 1 期的 DLL 搜尋強化（新增的 COM 與 shell32 呼叫都從 System32 載入）。
- CLI 結束碼沿用第 1 期：0 成功、1 錯誤、2 用法錯誤、3 找不到、6 使用者取消；`--json` 輸出都帶 `"schemaVersion": 1`。
- 每個任務最後一步是 commit，commit 訊息最後一行必須是：`Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`。
- clippy 1.91 常見陷阱：`format!` 參數要內嵌；`#[cfg(test)] mod tests` 必須在檔案最後；匯出（`pub`）的函式不可把 `HWND` 等裸指標參數直接傳給 unsafe 函式（`not_unsafe_ptr_arg_deref`），所以 GUI 的新函式一律 `pub(crate)` 或私有。

---

## File Structure

| 路徑 | 狀態 | 責任 |
| --- | --- | --- |
| `upstream-assets.ps1` | 修改 | `Test-SkillPath`、`Get-OfficialSkillFile` |
| `update-upstream.ps1` | 修改 | 從 GitHub tree 列出 Skill 檔案、計算雜湊、寫入 `upstream.json` 的 `skill` |
| `upstream.json` | 修改（由腳本產生） | 新增 `skill { version, commit, files[{path, sha256}] }` |
| `package-windows.ps1` | 修改 | 驗證 `skill` 固定值，下載並驗證每個 Skill 檔案，放進套件 `skill\` |
| `tray/Cargo.toml` | 修改 | 新增 `Win32_System_Com`、`Win32_UI_Shell_Common` feature |
| `tray/src/lib.rs` | 修改 | 加入 `sha256`、`skill` 模組 |
| `tray/src/sha256.rs` | 新增 | SHA-256 |
| `tray/src/skill/mod.rs` | 新增 | Skill 子模組清單 |
| `tray/src/skill/bundle.rs` | 新增 | `Bundle`：編譯時嵌入的 Skill 清單、讀取時驗證雜湊 |
| `tray/src/skill/layout.rs` | 新增 | `Agent`、`CopyKind`、`Entry`：安裝位置與受管路徑規則 |
| `tray/src/skill/marker.rs` | 新增 | `.gputw-skill.json` |
| `tray/src/skill/plan.rs` | 新增 | 逐檔更新決策（純邏輯） |
| `tray/src/skill/files.rs` | 新增 | `ProjectRoot`：專案資料夾內的安全讀寫 |
| `tray/src/skill/projects.rs` | 新增 | `skill-projects.json` |
| `tray/src/skill/diff.rs` | 新增 | unified diff |
| `tray/src/skill/engine.rs` | 新增 | `SkillService`：安裝、更新、狀態、差異、釘選、清單 |
| `tray/src/skill/testing.rs` | 新增 | 測試用的 Skill 套件與專案資料夾（只在測試編譯） |
| `tray/src/text.rs` | 修改 | Skill 相關字串、`cli_usage` 加入 `skill` 指令 |
| `tray/src/cli/mod.rs` | 修改 | `Context::skill_bundle`、分派 `skill` |
| `tray/src/cli/testing.rs` | 修改 | `Harness::skill` |
| `tray/src/cli/skill.rs` | 新增 | `skill install／update／status／diff／pin／unpin／list` |
| `tray/src/gui/mod.rs` | 修改 | 加入 `skill_tab` 模組 |
| `tray/src/gui/skill_tab.rs` | 新增 | 管理視窗的「Skill」分頁、資料夾選擇、AI 工具選擇 |
| `tray/src/gui/manager.rs` | 修改 | 第二個分頁、切換分頁、轉送命令與通知 |
| `tests/test_portable.py` | 修改 | `SkillInstallTests` |
| `README.md`、`README.zh-TW.md`、`README.ja.md`、`README.ko.md` | 修改 | Skill 安裝說明、安全注意事項、套件內容 |

---

### Task 1: 把固定版本的 Skill 打包進套件

`update-upstream.ps1` 從 GitHub 的 git tree 列出 `repoCommit` 中屬於 Skill 的檔案，下載後計算 SHA-256，寫進 `upstream.json` 的 `skill`。`package-windows.ps1` 依這些雜湊下載、驗證，放進套件的 `skill\`。符號連結（mode `120000`）、submodule（`160000`）或名稱不合規則的項目一律讓腳本停下，交給人審查。

**Files:**
- Modify: `upstream-assets.ps1`（檔案最後加入兩個函式）
- Modify: `update-upstream.ps1`（`Read-OfficialRelease` 與 Apply 區段）
- Modify: `upstream.json`（由 `update-upstream.ps1` 產生，不手動編輯）
- Modify: `package-windows.ps1`（固定值檢查與 `$files` 清單）

**Interfaces:**
- Consumes: 既有的 `Get-OfficialAsset`、`Get-OfficialMcpSourceBase`、`Read-OfficialRelease`、`$upstream`、`$files`、`$cache`。
- Produces:
  - PowerShell：`Test-SkillPath($Path) -> bool`（`SKILL.md`、`LICENSE`，或 `guides|references|scripts|commands/` 之下每段都符合 `^[A-Za-z0-9_-][A-Za-z0-9._-]*$`、不以 `.` 結尾、不是 Windows 裝置名稱）；`Get-OfficialSkillFile($Cache, $Commit, $Path, $Hash) -> string`（快取於 `$Cache/skill-<commit>/<path>`）。
  - `upstream.json` 新欄位（Task 2 的 `Bundle::pinned` 以 `include_bytes!` 讀取）：

    ```json
    "skill": {
      "version": "1.3.0",
      "commit": "<repoCommit>",
      "files": [ { "path": "commands/gputw-debug.md", "sha256": "<64 位大寫十六進位>" } ]
    }
    ```

    `version` 是 `repoTag` 去掉 `v`；`commit` 必須等於 `repoCommit`。
  - 套件多出 `dist/GPUtw-MCP/skill/<path>`（Task 2 起由 `Bundle::beside_exe` 讀取）。

- [ ] **Step 1: 先確認輔助函式還不存在**

Run（PowerShell 7，repo 根目錄）：

```powershell
pwsh -NoProfile -Command ". ./upstream-assets.ps1; Test-SkillPath 'SKILL.md'"
```

Expected: 錯誤訊息 `The term 'Test-SkillPath' is not recognized…`。

- [ ] **Step 2: 加入 `Test-SkillPath` 與 `Get-OfficialSkillFile`**

在 `upstream-assets.ps1` 最後（`Get-OfficialMcpSourceBase` 之後）加入：

```powershell
function Test-SkillPath($Path) {
    if ($Path -cin 'SKILL.md', 'LICENSE') { return $true }
    $parts = $Path -split '/'
    if ($parts.Count -lt 2 -or $parts[0] -cnotin 'guides', 'references', 'scripts', 'commands') { return $false }
    foreach ($part in $parts[1..($parts.Count - 1)]) {
        if ($part -cnotmatch '^[A-Za-z0-9_-][A-Za-z0-9._-]*$' -or $part.EndsWith('.') -or
            $part.Split('.')[0] -imatch '^(?:con|prn|aux|nul|com\d|lpt\d)$') {
            return $false
        }
    }
    return $true
}

function Get-OfficialSkillFile($Cache, $Commit, $Path, $Hash) {
    if (-not (Test-SkillPath $Path)) { throw "Invalid Skill path $Path." }
    $segments = $Path.Split('/')
    $directory = Join-Path $Cache "skill-$Commit"
    if ($segments.Count -gt 1) { $directory = Join-Path $directory ($segments[0..($segments.Count - 2)] -join '/') }
    Get-OfficialAsset $directory "$(Get-OfficialMcpSourceBase $Commit)/$Path" $segments[-1] $Hash
}
```

- [ ] **Step 3: 確認路徑規則**

```powershell
pwsh -NoProfile -Command @'
. ./upstream-assets.ps1
foreach ($path in 'SKILL.md', 'LICENSE', 'guides/lang-standards/python.md', 'scripts/examples/deploy_and_wait.sh', 'commands/gputw-debug.md') {
    "$path $(Test-SkillPath $path)"
}
foreach ($path in 'README.md', 'mcp/package.json', '.github/x', 'guides/../x', 'guides/.hidden', 'guides/', 'commands/CON.md', 'guides/a b.md', 'scripts', 'guides/x.') {
    "$path $(Test-SkillPath $path)"
}
'@
```

Expected：前 5 行結尾是 `True`，後 10 行結尾是 `False`。

- [ ] **Step 4: `update-upstream.ps1` 產生 Skill 固定值**

在 `update-upstream.ps1` 的 `Read-OfficialRelease` 裡，把

```powershell
    $packageLock = Get-OfficialAsset $stage "$source/mcp/package-lock.json" 'GPUtw-source-package-lock.json'
```

換成

```powershell
    $packageLock = Get-OfficialAsset $stage "$source/mcp/package-lock.json" 'GPUtw-source-package-lock.json'
    $tree = Invoke-RestMethod -Uri "$github/git/trees/$($repoCommit)?recursive=1" -UserAgent 'GPUtw-MCP-Windows-Packager' -TimeoutSec 30
    if ($tree.truncated) { throw "The GPUtw repository tree at $repoCommit is too large to list." }
    $skillFiles = foreach ($item in $tree.tree) {
        $top = $item.path.Split('/')[0]
        if ($item.type -ceq 'tree' -or ($item.path -cnotin 'SKILL.md', 'LICENSE' -and
            $top -cnotin 'guides', 'references', 'scripts', 'commands')) { continue }
        if ($item.type -cne 'blob' -or $item.mode -cnotin '100644', '100755' -or -not (Test-SkillPath $item.path)) {
            throw "Review Skill entry $($item.path) ($($item.type) $($item.mode)). Links, submodules and unusual names are not packaged."
        }
        $file = Get-OfficialSkillFile $stage $repoCommit $item.path $null
        [ordered]@{ path = $item.path; sha256 = (Get-FileHash -LiteralPath $file).Hash }
    }
    foreach ($required in 'SKILL.md', 'LICENSE') {
        if ($required -cnotin @($skillFiles | ForEach-Object { $_.path })) { throw "The GPUtw repository at $Tag has no $required." }
    }
```

再把 `$candidate` 結尾的

```powershell
        node = $current.node
    }
```

換成

```powershell
        node = $current.node
        skill = [ordered]@{
            version = $Tag.Substring(1)
            commit = $repoCommit
            files = @($skillFiles | Sort-Object { $_.path } -CaseSensitive)
        }
    }
```

最後在 Apply 區段把 `$reviewedKeys = @{}` 那一行換成

```powershell
$reviewedSkill = $reviewed.skill
$candidateSkill = $release.candidate.skill
$reviewedFiles = @($reviewedSkill.files)
$sameSkill = $null -ne $reviewedSkill -and $reviewedSkill.version -ceq $candidateSkill.version -and
    $reviewedSkill.commit -ceq $candidateSkill.commit -and $reviewedFiles.Count -eq $candidateSkill.files.Count
if ($sameSkill) {
    for ($index = 0; $index -lt $reviewedFiles.Count; $index++) {
        if ($reviewedFiles[$index].path -cne $candidateSkill.files[$index].path -or
            $reviewedFiles[$index].sha256 -ne $candidateSkill.files[$index].sha256) {
            $sameSkill = $false
        }
    }
}
if (-not $sameSkill) {
    throw 'The reviewed skill pins do not match the official GPUtw release.'
}
$reviewedKeys = @{}
```

逐欄比較而不比較 `ConvertTo-Json` 的字串：PowerShell 7.3 之前 `ConvertFrom-Json -AsHashtable` 回傳無序的 `Hashtable`，鍵的順序可能和 `[ordered]` 的候選值不同，整段字串比較會誤判。

`$item.type -ceq 'tree'` 的資料夾項目直接略過；其他不在 Skill 範圍的項目（`mcp/`、`.github/`、`.claude-plugin/`、`.agents/`、`README.md`…）也略過。Skill 範圍內只接受一般檔案（mode `100644` 或 `100755`）。

- [ ] **Step 5: 重新產生並審查 `upstream.json`**

需要網路。沿用目前固定的版本：

```powershell
.\update-upstream.ps1 -RepoTag v1.3.0 -McpVersion 1.2.0
```

Expected：最後兩行為 `Prepared …\.npm-cache\upstream-preview\v1.3.0-1.2.0-<guid>\candidate-upstream.json` 與審查提醒。打開印出的 `candidate-upstream.json` 審查 `skill`：

```powershell
$candidate = Get-ChildItem .npm-cache/upstream-preview -Recurse -Filter candidate-upstream.json |
    Sort-Object LastWriteTime | Select-Object -Last 1
$skill = (Get-Content -Raw $candidate.FullName | ConvertFrom-Json).skill
$skill.version; $skill.commit; $skill.files.Count
$skill.files.path | Where-Object { $_ -match '^(mcp|\.github|\.claude-plugin|\.agents)/' }
```

Expected：`1.3.0`、`56d14a4102264d3906cb0d70b99b34b453a349a8`、`37`，最後一個指令沒有輸出。逐一看過 `$skill.files.path`（`SKILL.md`、`LICENSE`、`commands/` 4 個、`guides/` 16 個、`references/` 3 個、`scripts/` 12 個）確認都是要給 AI 助理的內容，然後套用：

```powershell
.\update-upstream.ps1 -ReviewedManifest $candidate.FullName
git diff --stat -- upstream.json
```

Expected：`Updated upstream.json to GPUtw MCP 1.2.0 (v1.3.0). …`；`git diff` 只顯示 `upstream.json` 新增約 150 行（`skill` 區塊），其他欄位不變。若其他欄位也變了，先停下來找原因，不要 commit。

- [ ] **Step 6: `package-windows.ps1` 打包 Skill**

在 `package-windows.ps1` 把四個 SHA-256 固定值的檢查迴圈

```powershell
    if ($hash -notmatch '^[0-9a-f]{64}$') { throw 'upstream.json must include each required SHA-256 pin.' }
}
```

換成

```powershell
    if ($hash -notmatch '^[0-9a-f]{64}$') { throw 'upstream.json must include each required SHA-256 pin.' }
}
$skill = $upstream.skill
if (-not $skill -or $skill.commit -cne $upstream.repoCommit -or $skill.version -cne $upstream.repoTag.Substring(1) -or
    -not @($skill.files | Where-Object { $_.path -ceq 'SKILL.md' }).Count) {
    throw 'upstream.json must pin the Skill files of the bundled GPUtw release. Run update-upstream.ps1.'
}
foreach ($file in $skill.files) {
    if (-not (Test-SkillPath $file.path) -or $file.sha256 -notmatch '^[0-9a-f]{64}$') {
        throw "Invalid Skill pin $($file.path) in upstream.json."
    }
}
```

再把

```powershell
    if ($VerifyUpstream) {
        "Verified GPUtw MCP $mcpVersion ($($upstream.repoTag)), Node.js $nodeVersion, and $($upstream.bundledNotices.Count) bundled license inventories."
```

換成

```powershell
    foreach ($file in $skill.files) {
        $files["skill/$($file.path)"] = Get-OfficialSkillFile $cache $skill.commit $file.path $file.sha256
    }
    if ($VerifyUpstream) {
        "Verified GPUtw MCP $mcpVersion ($($upstream.repoTag)), Node.js $nodeVersion, $($upstream.bundledNotices.Count) bundled license inventories, and $($skill.files.Count) Skill files."
```

字串結尾的 `"` 不可漏掉，否則整個 `package-windows.ps1` 無法解析。下一行既有的 `return` 與之後的 `}` 維持不變。

`$files` 的每一項都會複製到 `dist/GPUtw-MCP/<相對路徑>` 並加入 zip，所以不必改後面的打包迴圈。

- [ ] **Step 7: 驗證固定值與 Rust 建置**

```powershell
.\package-windows.ps1 -VerifyUpstream
Get-ChildItem .npm-cache/portable-sources -Directory -Filter 'skill-*' | Select-Object Name
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all -- --check
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml
cargo +1.91.0 clippy --locked --manifest-path tray/Cargo.toml --all-targets -- -D warnings
```

Expected：`Verified GPUtw MCP 1.2.0 (v1.3.0), Node.js 22.23.5, 8 bundled license inventories, and 37 Skill files.`；快取資料夾 `skill-56d14a4102264d3906cb0d70b99b34b453a349a8`；三個 cargo 指令通過（`updates.rs` 以 `include_bytes!` 讀取的 `upstream.json` 多了一個欄位，不影響既有解析）。

- [ ] **Step 8: Commit**

```powershell
git add upstream-assets.ps1 update-upstream.ps1 package-windows.ps1 upstream.json
git commit -m "Pin and package the GPUtw Skill files" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 2: SHA-256、套件內的 Skill 與安裝位置規則

**Files:**
- Create: `tray/src/sha256.rs`, `tray/src/skill/mod.rs`, `tray/src/skill/layout.rs`, `tray/src/skill/bundle.rs`, `tray/src/skill/testing.rs`
- Modify: `tray/src/lib.rs`

**Interfaces:**
- Consumes: Task 1 的 `upstream.json` `skill` 欄位；第 1 期的 `data::TestDir`（`create() -> TestDir`、`pub dir: DataDir`、`DataDir::root(&self) -> &Path`）。
- Produces:
  - `gputw_mcp::sha256::digest(data: &[u8]) -> [u8; 32]`、`sha256::hex_digest(data: &[u8]) -> String`（小寫十六進位）。
  - `gputw_mcp::skill::layout`：
    - `MARKER_FILE: &str = ".gputw-skill.json"`。
    - `Agent { Claude, Codex, Gemini }`（`Copy`, `Ord`）：`ALL`、`as_str(self) -> &'static str`（`claude`／`codex`／`gemini`）、`parse(&str) -> Option<Agent>`、`label(self) -> &'static str`（`Claude Code`／`Codex`／`Gemini CLI`）、`copy(self) -> CopyKind`。
    - `parse_agents(text: &str) -> Option<Vec<Agent>>`（逗號分隔，排序去重；空字串或未知名稱為 `None`）、`labels(agents: &[Agent]) -> String`（`"Codex, Gemini CLI"`）、`copies_for(agents: &[Agent]) -> Vec<CopyKind>`。
    - `CopyKind { Claude, Agents }`（`Copy`, `Ord`）：`ALL`、`dir(self) -> &'static str`（`.claude/skills/gputw`／`.agents/skills/gputw`）、`marker_path(self) -> String`、`entries(self, files: &[BundleFile]) -> Vec<Entry>`、`owns(self, dest: &str) -> bool`。
    - `Entry { pub dest: String, pub source: String, pub sha256: String }`（`dest` 是專案相對路徑，用 `/`）。
    - `is_safe_path(&str) -> bool`、`is_safe_component(&str) -> bool`。
  - `gputw_mcp::skill::bundle`：`BundleFile { pub path: String, pub sha256: String }`、`Bundle { pub version: String, pub commit: String, pub root: PathBuf, pub files: Vec<BundleFile> }`（`Clone`）：`from_manifest(&Value, root: PathBuf) -> io::Result<Bundle>`、`pinned(root: PathBuf) -> io::Result<Bundle>`、`beside_exe() -> io::Result<Bundle>`（執行檔旁的 `skill` 資料夾，不存在時 `NotFound`）、`file(&self, path: &str) -> Option<&BundleFile>`、`read(&self, path: &str) -> io::Result<Vec<u8>>`（雜湊不符時 `InvalidData`）；`is_bundle_path(&str) -> bool`、`version_parts(&str) -> Option<[u64; 3]>`（`x.y.z`，陣列比較即版本先後）、`is_version(&str) -> bool`、`is_commit(&str) -> bool`（40 碼小寫十六進位）。`Bundle.files` 的 `sha256` 是套件檔案原始位元組的雜湊，只用來驗證套件完整性。
  - 測試專用 `gputw_mcp::skill::testing`：`TestBundle { pub dir: TestDir, pub bundle: Bundle }`（`create(version: &str, files: &[(&str, &str)]) -> TestBundle`，commit 由版本號補零成 40 碼）、`TestProject { pub path: PathBuf }`（`create()`、`file(&str) -> PathBuf`、`read(&str) -> Option<String>`、`write(&str, &str)`）。

- [ ] **Step 1: 寫 SHA-256 的測試與空殼**

建立 `tray/src/sha256.rs`（`compress` 先留空殼）：

```rust
//! SHA-256 (FIPS 180-4) for Skill file hashes, without another crate or system DLL.

const ROUND: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

const INITIAL: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

pub fn digest(data: &[u8]) -> [u8; 32] {
    let mut state = INITIAL;
    let bits = (data.len() as u64).wrapping_mul(8);
    let mut blocks = data.chunks_exact(64);
    for block in &mut blocks {
        compress(&mut state, block);
    }
    let mut tail = blocks.remainder().to_vec();
    tail.push(0x80);
    while tail.len() % 64 != 56 {
        tail.push(0);
    }
    tail.extend_from_slice(&bits.to_be_bytes());
    for block in tail.chunks_exact(64) {
        compress(&mut state, block);
    }
    let mut output = [0u8; 32];
    for (bytes, word) in output.chunks_exact_mut(4).zip(state) {
        bytes.copy_from_slice(&word.to_be_bytes());
    }
    output
}

/// Lowercase hexadecimal SHA-256.
pub fn hex_digest(data: &[u8]) -> String {
    digest(data)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn compress(state: &mut [u32; 8], block: &[u8]) {
    let _ = (state, block, ROUND);
}

#[cfg(test)]
mod tests {
    use super::hex_digest;

    #[test]
    fn matches_the_fips_test_vectors() {
        assert_eq!(
            hex_digest(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex_digest(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex_digest(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        assert_eq!(
            hex_digest(&vec![b'a'; 1_000_000]),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn padding_boundaries_differ() {
        let lengths = [55, 56, 63, 64, 65];
        let hashes: Vec<String> = lengths.iter().map(|n| hex_digest(&vec![0u8; *n])).collect();
        for (index, hash) in hashes.iter().enumerate() {
            assert_eq!(hash.len(), 64);
            assert!(!hashes[index + 1..].contains(hash));
        }
    }
}
```

- [ ] **Step 2: 寫安裝位置與套件的測試與空殼**

建立 `tray/src/skill/mod.rs`：

```rust
//! Installs and updates the GPUtw Skill in project folders.

pub mod bundle;
pub mod layout;
#[cfg(test)]
pub mod testing;
```

建立 `tray/src/skill/layout.rs`（`is_safe_component` 先留空殼）：

```rust
//! Where each Skill copy lives in a project, and which paths a copy may manage.

use crate::skill::bundle::BundleFile;

pub const MARKER_FILE: &str = ".gputw-skill.json";
const CLAUDE_COMMANDS: &str = ".claude/commands/";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Agent {
    Claude,
    Codex,
    Gemini,
}

impl Agent {
    pub const ALL: [Agent; 3] = [Agent::Claude, Agent::Codex, Agent::Gemini];

    pub fn as_str(self) -> &'static str {
        match self {
            Agent::Claude => "claude",
            Agent::Codex => "codex",
            Agent::Gemini => "gemini",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|agent| agent.as_str() == text)
    }

    pub fn label(self) -> &'static str {
        match self {
            Agent::Claude => "Claude Code",
            Agent::Codex => "Codex",
            Agent::Gemini => "Gemini CLI",
        }
    }

    pub fn copy(self) -> CopyKind {
        match self {
            Agent::Claude => CopyKind::Claude,
            Agent::Codex | Agent::Gemini => CopyKind::Agents,
        }
    }
}

/// `claude,codex` becomes a sorted list without duplicates; an empty or unknown name is `None`.
pub fn parse_agents(text: &str) -> Option<Vec<Agent>> {
    let mut agents = text
        .split(',')
        .map(|part| Agent::parse(part.trim()))
        .collect::<Option<Vec<_>>>()?;
    agents.sort();
    agents.dedup();
    Some(agents)
}

/// "Claude Code, Codex" for messages and the manager window.
pub fn labels(agents: &[Agent]) -> String {
    let names: Vec<&str> = agents.iter().map(|agent| agent.label()).collect();
    names.join(", ")
}

/// One folder per kind. Codex and Gemini CLI share the `.agents` copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CopyKind {
    Claude,
    Agents,
}

impl CopyKind {
    pub const ALL: [CopyKind; 2] = [CopyKind::Claude, CopyKind::Agents];

    /// Project-relative, with forward slashes.
    pub fn dir(self) -> &'static str {
        match self {
            CopyKind::Claude => ".claude/skills/gputw",
            CopyKind::Agents => ".agents/skills/gputw",
        }
    }

    pub fn marker_path(self) -> String {
        format!("{}/{MARKER_FILE}", self.dir())
    }

    /// Every packaged file, plus Claude's `commands/gputw-*.md` copied to `.claude/commands/`.
    pub fn entries(self, files: &[BundleFile]) -> Vec<Entry> {
        let mut entries = Vec::new();
        for file in files {
            entries.push(Entry {
                dest: format!("{}/{}", self.dir(), file.path),
                source: file.path.clone(),
                sha256: file.sha256.clone(),
            });
            if self == CopyKind::Claude {
                if let Some(name) = file
                    .path
                    .strip_prefix("commands/")
                    .filter(|name| is_command(name))
                {
                    entries.push(Entry {
                        dest: format!("{CLAUDE_COMMANDS}{name}"),
                        source: file.path.clone(),
                        sha256: file.sha256.clone(),
                    });
                }
            }
        }
        entries
    }

    /// Marker files live in the project, where anyone with access can edit them, so every
    /// recorded path must stay inside this copy's own locations.
    pub fn owns(self, dest: &str) -> bool {
        let inside = dest
            .strip_prefix(self.dir())
            .and_then(|rest| rest.strip_prefix('/'))
            .is_some_and(is_safe_path);
        let command =
            self == CopyKind::Claude && dest.strip_prefix(CLAUDE_COMMANDS).is_some_and(is_command);
        inside || command
    }
}

/// The copies needed for a set of AI tools, in a stable order.
pub fn copies_for(agents: &[Agent]) -> Vec<CopyKind> {
    let mut copies: Vec<CopyKind> = agents.iter().map(|agent| agent.copy()).collect();
    copies.sort();
    copies.dedup();
    copies
}

/// One managed file: where it goes in the project and which packaged file it comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub dest: String,
    pub source: String,
    pub sha256: String,
}

fn is_command(name: &str) -> bool {
    name.starts_with("gputw-") && name.ends_with(".md") && is_safe_component(name)
}

pub fn is_safe_path(path: &str) -> bool {
    path.split('/').all(is_safe_component)
}

/// A plain file or folder name: no leading dot, no separators, no Windows device names.
pub fn is_safe_component(part: &str) -> bool {
    let _ = part;
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str) -> BundleFile {
        BundleFile {
            path: path.to_owned(),
            sha256: "a".repeat(64),
        }
    }

    #[test]
    fn agent_lists_parse_sorted_and_unique() {
        assert_eq!(
            parse_agents("gemini, claude,gemini"),
            Some(vec![Agent::Claude, Agent::Gemini])
        );
        assert_eq!(parse_agents(""), None);
        assert_eq!(labels(&[Agent::Codex, Agent::Gemini]), "Codex, Gemini CLI");
        assert_eq!(parse_agents("claude,cursor"), None);
        assert_eq!(
            copies_for(&[Agent::Gemini, Agent::Codex]),
            vec![CopyKind::Agents]
        );
        assert_eq!(
            copies_for(&Agent::ALL),
            vec![CopyKind::Claude, CopyKind::Agents]
        );
    }

    #[test]
    fn claude_commands_are_also_copied_to_the_commands_folder() {
        let files = [
            file("SKILL.md"),
            file("commands/gputw-debug.md"),
            file("commands/notes.md"),
        ];
        let claude: Vec<String> = CopyKind::Claude
            .entries(&files)
            .into_iter()
            .map(|entry| entry.dest)
            .collect();
        assert_eq!(
            claude,
            [
                ".claude/skills/gputw/SKILL.md",
                ".claude/skills/gputw/commands/gputw-debug.md",
                ".claude/commands/gputw-debug.md",
                ".claude/skills/gputw/commands/notes.md",
            ]
        );
        let agents: Vec<String> = CopyKind::Agents
            .entries(&files)
            .into_iter()
            .map(|entry| entry.dest)
            .collect();
        assert_eq!(
            agents,
            [
                ".agents/skills/gputw/SKILL.md",
                ".agents/skills/gputw/commands/gputw-debug.md",
                ".agents/skills/gputw/commands/notes.md",
            ]
        );
    }

    #[test]
    fn copies_own_only_their_own_locations() {
        assert!(CopyKind::Claude.owns(".claude/skills/gputw/guides/00-getting-started.md"));
        assert!(CopyKind::Claude.owns(".claude/commands/gputw-deploy.md"));
        assert!(CopyKind::Agents.owns(".agents/skills/gputw/SKILL.md"));
        for dest in [
            ".claude/commands/other.md",
            ".claude/skills/gputw/../../../outside.md",
            ".claude/skills/gputw/.gputw-skill.json",
            ".claude/skills/gputw",
            ".claude/skills/gputw/",
            ".claude/skills/gputw//SKILL.md",
            ".claude/skills/gputw/a\\b.md",
            ".claude/skills/gputw/CON.md",
            ".claude/skills/gputwx/SKILL.md",
            "C:/Windows/win.ini",
        ] {
            assert!(!CopyKind::Claude.owns(dest), "{dest}");
        }
        assert!(!CopyKind::Agents.owns(".claude/commands/gputw-deploy.md"));
        assert!(!CopyKind::Agents.owns(".claude/skills/gputw/SKILL.md"));
    }

    #[test]
    fn safe_components_reject_dots_and_device_names() {
        for part in [
            "SKILL.md",
            "00-start.md",
            "gputw_client.py",
            "lang-standards",
        ] {
            assert!(is_safe_component(part), "{part}");
        }
        for part in [
            "",
            ".",
            "..",
            ".hidden",
            "a b",
            "a:b",
            "nul",
            "COM1.txt",
            "lpt9",
            "trailing.",
        ] {
            assert!(!is_safe_component(part), "{part}");
        }
    }
}
```

建立 `tray/src/skill/bundle.rs`（`is_bundle_path` 先留空殼）：

```rust
//! The Skill files inside this package, as pinned in `upstream.json`.

use crate::sha256;
use crate::skill::layout::is_safe_component;
use serde_json::Value;
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;

const PINNED: &[u8] = include_bytes!("../../../upstream.json");
const FOLDERS: [&str; 4] = ["guides", "references", "scripts", "commands"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BundleFile {
    /// Relative to the package's `skill` folder, with forward slashes.
    pub path: String,
    /// Lowercase hexadecimal SHA-256.
    pub sha256: String,
}

#[derive(Clone, Debug)]
pub struct Bundle {
    pub version: String,
    pub commit: String,
    pub root: PathBuf,
    pub files: Vec<BundleFile>,
}

impl Bundle {
    pub fn from_manifest(manifest: &Value, root: PathBuf) -> io::Result<Self> {
        let skill = &manifest["skill"];
        let version = skill["version"]
            .as_str()
            .filter(|version| is_version(version))
            .ok_or_else(|| invalid("version"))?;
        let commit = skill["commit"]
            .as_str()
            .filter(|commit| is_commit(commit))
            .ok_or_else(|| invalid("commit"))?;
        let mut files = Vec::new();
        let mut seen = BTreeSet::new();
        for file in skill["files"].as_array().ok_or_else(|| invalid("files"))? {
            let path = file["path"]
                .as_str()
                .filter(|path| is_bundle_path(path))
                .ok_or_else(|| invalid("path"))?;
            let hash = file["sha256"]
                .as_str()
                .filter(|hash| {
                    hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
                .ok_or_else(|| invalid("sha256"))?;
            if !seen.insert(path.to_ascii_lowercase()) {
                return Err(invalid("path"));
            }
            files.push(BundleFile {
                path: path.to_owned(),
                sha256: hash.to_ascii_lowercase(),
            });
        }
        if !files.iter().any(|file| file.path == "SKILL.md") {
            return Err(invalid("SKILL.md"));
        }
        Ok(Self {
            version: version.to_owned(),
            commit: commit.to_owned(),
            root,
            files,
        })
    }

    /// The pins compiled into this executable, with files under `root`.
    pub fn pinned(root: PathBuf) -> io::Result<Self> {
        let manifest: Value = serde_json::from_slice(PINNED)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        Self::from_manifest(&manifest, root)
    }

    /// The `skill` folder next to the running executable.
    pub fn beside_exe() -> io::Result<Self> {
        let bundle = Self::pinned(env::current_exe()?.with_file_name("skill"))?;
        if !bundle.root.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                bundle.root.display().to_string(),
            ));
        }
        Ok(bundle)
    }

    pub fn file(&self, path: &str) -> Option<&BundleFile> {
        self.files.iter().find(|file| file.path == path)
    }

    /// Reads a packaged file and checks it against the pinned hash.
    pub fn read(&self, path: &str) -> io::Result<Vec<u8>> {
        let file = self
            .file(path)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, path.to_owned()))?;
        let bytes = fs::read(self.root.join(path.replace('/', "\\")))?;
        if sha256::hex_digest(&bytes) != file.sha256 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, path.to_owned()));
        }
        Ok(bytes)
    }
}

/// `SKILL.md`, `LICENSE`, or a plain path under `guides`, `references`, `scripts` or `commands`.
pub fn is_bundle_path(path: &str) -> bool {
    let _ = (path, FOLDERS, is_safe_component);
    false
}

/// `major.minor.patch`, digits only. Comparing the arrays orders versions.
pub fn version_parts(text: &str) -> Option<[u64; 3]> {
    let parts: Vec<&str> = text.split('.').collect();
    let [major, minor, patch] = parts.as_slice() else {
        return None;
    };
    let number = |part: &str| -> Option<u64> {
        if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        part.parse().ok()
    };
    Some([number(major)?, number(minor)?, number(patch)?])
}

pub fn is_version(text: &str) -> bool {
    version_parts(text).is_some()
}

/// A full commit id: 40 lowercase hexadecimal characters.
pub fn is_commit(text: &str) -> bool {
    text.len() == 40
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn invalid(field: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("upstream.json has no valid skill {field}"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skill::testing::TestBundle;
    use serde_json::json;

    fn manifest(files: Value) -> Value {
        json!({ "skill": {
            "version": "1.3.0",
            "commit": "56d14a4102264d3906cb0d70b99b34b453a349a8",
            "files": files,
        }})
    }

    #[test]
    fn manifests_accept_only_skill_content() {
        let hash = "AB".repeat(32);
        let bundle = Bundle::from_manifest(
            &manifest(json!([
                { "path": "SKILL.md", "sha256": hash },
                { "path": "guides/lang-standards/python.md", "sha256": hash },
            ])),
            PathBuf::from(r"C:\pkg\skill"),
        )
        .unwrap();
        assert_eq!(bundle.version, "1.3.0");
        assert_eq!(bundle.files[1].sha256, "ab".repeat(32));
        for path in [
            "mcp/package.json",
            ".github/workflows/validate.yml",
            "guides/../x",
            "README.md",
            "guides/",
        ] {
            let files =
                json!([{ "path": "SKILL.md", "sha256": hash }, { "path": path, "sha256": hash }]);
            assert!(
                Bundle::from_manifest(&manifest(files), PathBuf::new()).is_err(),
                "{path}"
            );
        }
        let without_skill = json!([{ "path": "LICENSE", "sha256": hash }]);
        assert!(Bundle::from_manifest(&manifest(without_skill), PathBuf::new()).is_err());
    }

    #[test]
    fn pinned_manifest_lists_the_skill() {
        let bundle = Bundle::pinned(PathBuf::new()).unwrap();
        assert!(bundle.file("SKILL.md").is_some());
        assert!(bundle.file("LICENSE").is_some());
        assert!(bundle.files.iter().all(|file| is_bundle_path(&file.path)));
    }

    #[test]
    fn reading_checks_the_pinned_hash() {
        let test = TestBundle::create("1.3.0", &[("SKILL.md", "skill"), ("guides/a.md", "a")]);
        assert_eq!(test.bundle.read("guides/a.md").unwrap(), b"a");
        fs::write(test.bundle.root.join(r"guides\a.md"), "tampered").unwrap();
        assert_eq!(
            test.bundle.read("guides/a.md").unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(
            test.bundle.read("guides/missing.md").unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
    }
}
```

`include_bytes!("../../../upstream.json")` 從 `tray/src/skill/` 往上三層，指向 repo 根目錄的 `upstream.json`（與 `updates.rs` 相同的檔案）。

建立 `tray/src/skill/testing.rs`：

```rust
//! Skill bundles and project folders on disk, for tests.

use crate::data::TestDir;
use crate::sha256;
use crate::skill::bundle::{Bundle, BundleFile};
use std::fs;
use std::path::PathBuf;

pub struct TestBundle {
    pub dir: TestDir,
    pub bundle: Bundle,
}

impl TestBundle {
    /// Writes `files` (path, content) under a temporary `skill` folder. The commit is
    /// derived from the version, so two versions never share one.
    pub fn create(version: &str, files: &[(&str, &str)]) -> Self {
        let dir = TestDir::create();
        let root = dir.dir.root().join("skill");
        let mut list = Vec::new();
        for (path, content) in files {
            let target = root.join(path.replace('/', "\\"));
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(&target, content).unwrap();
            list.push(BundleFile {
                path: (*path).to_owned(),
                sha256: sha256::hex_digest(content.as_bytes()),
            });
        }
        let bundle = Bundle {
            version: version.to_owned(),
            commit: format!("{:0>40}", version.replace('.', "")),
            root,
            files: list,
        };
        Self { dir, bundle }
    }
}

/// An empty project folder that is deleted with the returned guard.
pub struct TestProject {
    _dir: TestDir,
    pub path: PathBuf,
}

impl TestProject {
    pub fn create() -> Self {
        let dir = TestDir::create();
        let path = dir.dir.root().to_path_buf();
        fs::create_dir_all(&path).unwrap();
        Self { _dir: dir, path }
    }

    pub fn file(&self, relative: &str) -> PathBuf {
        self.path.join(relative.replace('/', "\\"))
    }

    pub fn read(&self, relative: &str) -> Option<String> {
        fs::read_to_string(self.file(relative)).ok()
    }

    pub fn write(&self, relative: &str, content: &str) {
        let path = self.file(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
}
```

在 `tray/src/lib.rs` 依字母順序加入 `pub mod sha256;` 與 `pub mod skill;`。

- [ ] **Step 3: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml -- sha256 skill`
Expected: `sha256::tests::matches_the_fips_test_vectors`、`padding_boundaries_differ`、`skill::layout::tests::copies_own_only_their_own_locations`、`claude_commands_are_also_copied_to_the_commands_folder`、`safe_components_reject_dots_and_device_names`、`skill::bundle::tests::manifests_accept_only_skill_content`、`pinned_manifest_lists_the_skill` FAIL。

- [ ] **Step 4: 實作**

在 `tray/src/sha256.rs` 把 `compress` 換成：

```rust
fn compress(state: &mut [u32; 8], block: &[u8]) {
    let mut schedule = [0u32; 64];
    for (word, bytes) in schedule.iter_mut().zip(block.chunks_exact(4)) {
        *word = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    }
    for index in 16..64 {
        let early = schedule[index - 15];
        let late = schedule[index - 2];
        let s0 = early.rotate_right(7) ^ early.rotate_right(18) ^ (early >> 3);
        let s1 = late.rotate_right(17) ^ late.rotate_right(19) ^ (late >> 10);
        schedule[index] = schedule[index - 16]
            .wrapping_add(s0)
            .wrapping_add(schedule[index - 7])
            .wrapping_add(s1);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for (constant, word) in ROUND.iter().zip(schedule) {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let choice = (e & f) ^ (!e & g);
        let first = h
            .wrapping_add(s1)
            .wrapping_add(choice)
            .wrapping_add(*constant)
            .wrapping_add(word);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let majority = (a & b) ^ (a & c) ^ (b & c);
        let second = s0.wrapping_add(majority);
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(first);
        d = c;
        c = b;
        b = a;
        a = first.wrapping_add(second);
    }
    for (word, value) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *word = word.wrapping_add(value);
    }
}
```

在 `tray/src/skill/layout.rs` 把 `is_safe_component` 換成以下兩個函式：

```rust
/// A plain file or folder name: no leading dot, no separators, no Windows device names.
pub fn is_safe_component(part: &str) -> bool {
    let mut bytes = part.bytes();
    let first = bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'));
    first
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        && !part.ends_with('.')
        && !is_device_name(part)
}

fn is_device_name(part: &str) -> bool {
    let stem = part
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    let numbered = stem.len() == 4
        && (stem.starts_with("COM") || stem.starts_with("LPT"))
        && stem.as_bytes()[3].is_ascii_digit();
    numbered || matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
}
```

在 `tray/src/skill/bundle.rs` 把 `is_bundle_path` 換成：

```rust
/// `SKILL.md`, `LICENSE`, or a plain path under `guides`, `references`, `scripts` or `commands`.
pub fn is_bundle_path(path: &str) -> bool {
    if path == "SKILL.md" || path == "LICENSE" {
        return true;
    }
    match path.split_once('/') {
        Some((folder, rest)) => FOLDERS.contains(&folder) && rest.split('/').all(is_safe_component),
        None => false,
    }
}
```

- [ ] **Step 5: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml -- sha256 skill`
Expected: 9 個測試 PASS（`sha256` 2 個、`layout` 4 個、`bundle` 3 個）。`pinned_manifest_lists_the_skill` 讀的是 Task 1 產生的 `upstream.json`；若它失敗，回到 Task 1 Step 5 檢查 `skill` 欄位。

- [ ] **Step 6: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先執行 `cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all`）。

```powershell
git add tray/src/lib.rs tray/src/sha256.rs tray/src/skill/mod.rs tray/src/skill/layout.rs tray/src/skill/bundle.rs tray/src/skill/testing.rs
git commit -m "Read the pinned Skill bundle and define install locations" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 3: 標記檔與逐檔更新規則

規格 5.3 的每一種情況都在 `plan.rs` 以純函式決定：輸入是標記檔記錄的「安裝時雜湊」、新版的 `Entry` 清單、目前本機每個檔案的雜湊，輸出是每個檔案的 `Step`。`engine.rs`（Task 6）只負責讀雜湊與執行。

**Files:**
- Create: `tray/src/skill/marker.rs`, `tray/src/skill/plan.rs`
- Modify: `tray/src/skill/mod.rs`

**Interfaces:**
- Consumes: Task 2 的 `Agent`、`CopyKind::{owns, agents 排序}`、`Entry`。
- Produces:
  - `gputw_mcp::skill::marker::SCHEMA_VERSION: u64 = 1`、`Marker { pub version: String, pub commit: String, pub agents: Vec<Agent>, pub files: BTreeMap<String, String> }`（`Clone`, `PartialEq`）：`from_json(kind: CopyKind, value: &Value) -> Option<Marker>`（schema 不是 1、格式錯誤、`skill.version` 不符合 `bundle::is_version` 或 `skill.commit` 不符合 `bundle::is_commit` 時 `None`，因為版本與 commit 會原樣顯示在終端機與清單中；不屬於 `kind` 的路徑與 AI 工具直接丟掉）、`to_json(&self) -> Value`。標記檔格式：

    ```json
    {
      "schemaVersion": 1,
      "skill": { "version": "1.3.0", "commit": "<40 碼>" },
      "agents": ["codex", "gemini"],
      "files": { ".agents/skills/gputw/SKILL.md": "<64 位小寫十六進位，CRLF 視同 LF 後的內容雜湊>" }
    }
    ```

  - `gputw_mcp::skill::plan`：
    - `Action { Install, Update, Unchanged, Adopt, KeepChanged, KeepDeleted, KeepUnmanaged, Remove, KeepRemoved, Forget, Overwrite, ForceRemove }`：`writes(self) -> bool`、`deletes(self) -> bool`、`kept(self) -> bool`（`KeepChanged`、`KeepRemoved`、`KeepUnmanaged`）。
    - `Step { pub dest: String, pub action: Action, pub source: Option<String>, pub recorded: Option<String> }`（`recorded` 是更新後要寫進標記檔的雜湊，`None` 表示移除該項）。
    - `Force { Nothing, All, Files(BTreeSet<String>) }`。
    - `plan(installed: &BTreeMap<String, String>, entries: &[Entry], local: &BTreeMap<String, String>, force: &Force) -> Vec<Step>`、`recorded(steps: &[Step]) -> BTreeMap<String, String>`、`local_changes(installed, local) -> (Vec<String>, Vec<String>)`（本地修改、已刪除）。

規格 5.3 與 `Action` 的對應：

| 本機狀況 | 預設 | `--force` 涵蓋該檔時 | 標記檔記錄 |
| --- | --- | --- | --- |
| 與安裝時相同、新版不同 | `Update` | 同左 | 新雜湊 |
| 已與新版相同 | `Unchanged` | 同左 | 新雜湊 |
| 本地修改 | `KeepChanged` | `Overwrite` | 舊安裝雜湊（下次仍判定為本地修改）／新雜湊 |
| 已被刪除 | `KeepDeleted` | `Overwrite`（放回） | 舊安裝雜湊／新雜湊 |
| 新版已移除、本機未修改 | `Remove` | 同左 | 移除 |
| 新版已移除、本機已修改 | `KeepRemoved` | `ForceRemove` | 舊安裝雜湊／移除 |
| 新版已移除、本機也不在 | `Forget` | 同左 | 移除 |
| 新版新增、目的地沒有檔案 | `Install` | 同左 | 新雜湊 |
| 新版新增、目的地已有相同內容 | `Adopt` | 同左 | 新雜湊 |
| 新版新增、目的地已有使用者的檔案 | `KeepUnmanaged`（永遠不碰） | 同左（不是本地修改，`--force` 不涵蓋） | 不記錄 |

不在任何 `Entry` 也不在標記檔裡的檔案（使用者自行新增）不會出現在 `plan` 的輸入中，所以永遠不碰。新版新增的目的地上已有使用者自己的檔案時，它從未由本程式安裝、也沒有記在標記檔裡，依 `GLOSSARY.md` 不算本地修改，所以 `--force <檔案>` 與 `--force-all` 都不會覆蓋它（規格 5.3「使用者自行新增的檔案 → 永遠不碰」）。

- [ ] **Step 1: 寫測試與空殼**

建立 `tray/src/skill/marker.rs`（`from_json` 先留空殼）：

```rust
//! `.gputw-skill.json`: what GPUtw MCP installed in one Skill copy.

use crate::skill::bundle::{is_commit, is_version};
use crate::skill::layout::{Agent, CopyKind};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

pub const SCHEMA_VERSION: u64 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marker {
    pub version: String,
    pub commit: String,
    pub agents: Vec<Agent>,
    /// Project-relative destination → `files::content_hash` (lowercase, CRLF read as LF) at
    /// install time.
    pub files: BTreeMap<String, String>,
}

impl Marker {
    /// `None` for a malformed file or an unknown schema. Entries outside `kind`'s own
    /// locations are dropped, because the file comes from the project.
    pub fn from_json(kind: CopyKind, value: &Value) -> Option<Self> {
        let _ = (kind, value);
        None
    }

    pub fn to_json(&self) -> Value {
        let files: Map<String, Value> = self
            .files
            .iter()
            .map(|(dest, hash)| (dest.clone(), json!(hash)))
            .collect();
        let agents: Vec<&str> = self.agents.iter().map(|agent| agent.as_str()).collect();
        json!({
            "schemaVersion": SCHEMA_VERSION,
            "skill": { "version": self.version, "commit": self.commit },
            "agents": agents,
            "files": files,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_round_trip() {
        let marker = Marker {
            version: "1.3.0".into(),
            commit: "c".repeat(40),
            agents: vec![Agent::Codex, Agent::Gemini],
            files: [(".agents/skills/gputw/SKILL.md".to_owned(), "a".repeat(64))].into(),
        };
        assert_eq!(
            Marker::from_json(CopyKind::Agents, &marker.to_json()),
            Some(marker)
        );
    }

    #[test]
    fn foreign_paths_agents_and_schemas_are_ignored() {
        let value = json!({
            "schemaVersion": 1,
            "skill": { "version": "1.3.0", "commit": "c".repeat(40) },
            "agents": ["claude", "codex", "cursor"],
            "files": {
                ".claude/skills/gputw/SKILL.md": "A".repeat(64),
                ".claude/skills/gputw/../../../Windows/win.ini": "a".repeat(64),
                ".agents/skills/gputw/SKILL.md": "a".repeat(64),
                ".claude/commands/gputw-debug.md": "not-a-hash",
            },
        });
        let marker = Marker::from_json(CopyKind::Claude, &value).unwrap();
        assert_eq!(marker.agents, [Agent::Claude]);
        assert_eq!(
            marker.files.into_iter().collect::<Vec<_>>(),
            [(".claude/skills/gputw/SKILL.md".to_owned(), "a".repeat(64))]
        );
        let newer = json!({ "schemaVersion": 2, "skill": {}, "agents": [], "files": {} });
        assert_eq!(Marker::from_json(CopyKind::Claude, &newer), None);
        for (version, commit) in [
            ("1.3.0\u{1b}]0;owned\u{7}", "c".repeat(40)),
            ("1.3.0\u{202e}", "c".repeat(40)),
            ("1.3.0", "c".repeat(39) + "\u{1b}"),
            ("1.3.0", "C".repeat(40)),
        ] {
            let crafted = json!({
                "schemaVersion": 1,
                "skill": { "version": version, "commit": commit },
                "agents": [],
                "files": {},
            });
            assert_eq!(
                Marker::from_json(CopyKind::Claude, &crafted),
                None,
                "{version:?} {commit:?}"
            );
        }
    }
}
```

建立 `tray/src/skill/plan.rs`（`plan` 先留空殼）：

```rust
//! Per-file update decisions. Pure: callers supply the local hashes and apply the steps.

use crate::skill::layout::Entry;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// New file, nothing at the destination.
    Install,
    /// Unchanged since install; replaced with the new version.
    Update,
    /// Already identical to the new version.
    Unchanged,
    /// New file that already exists with exactly the new content.
    Adopt,
    /// Local change, kept.
    KeepChanged,
    /// Deleted locally, not put back.
    KeepDeleted,
    /// New in this version, but a file the user created already sits there.
    KeepUnmanaged,
    /// Removed from the new version and unchanged locally; deleted.
    Remove,
    /// Removed from the new version but changed locally; kept.
    KeepRemoved,
    /// Removed from the new version and already gone locally.
    Forget,
    /// Forced: replaces a local change or restores a deleted file.
    Overwrite,
    /// Forced: deletes a changed file that the new version removed.
    ForceRemove,
}

impl Action {
    pub fn writes(self) -> bool {
        matches!(self, Action::Install | Action::Update | Action::Overwrite)
    }

    pub fn deletes(self) -> bool {
        matches!(self, Action::Remove | Action::ForceRemove)
    }

    /// Files reported as keeping a local change.
    pub fn kept(self) -> bool {
        matches!(
            self,
            Action::KeepChanged | Action::KeepRemoved | Action::KeepUnmanaged
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub dest: String,
    pub action: Action,
    /// The packaged file to copy from, when the new version has one.
    pub source: Option<String>,
    /// The hash to record in the marker after the update, or `None` to drop the entry.
    pub recorded: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Force {
    Nothing,
    All,
    /// Project-relative destinations, with forward slashes.
    Files(BTreeSet<String>),
}

impl Force {
    fn covers(&self, dest: &str) -> bool {
        match self {
            Force::Nothing => false,
            Force::All => true,
            Force::Files(files) => files.contains(dest),
        }
    }
}

/// `installed` is the marker's destination → hash at install time; `local` holds the hash of
/// every destination that currently exists.
pub fn plan(
    installed: &BTreeMap<String, String>,
    entries: &[Entry],
    local: &BTreeMap<String, String>,
    force: &Force,
) -> Vec<Step> {
    let _ = (installed, entries, local, force);
    Vec::new()
}

/// The marker's new file list. Kept files keep their old install hash, so the next update
/// still sees them as local changes.
pub fn recorded(steps: &[Step]) -> BTreeMap<String, String> {
    steps
        .iter()
        .filter_map(|step| Some((step.dest.clone(), step.recorded.clone()?)))
        .collect()
}

/// Installed files that now differ (local changes) and installed files that are gone.
pub fn local_changes(
    installed: &BTreeMap<String, String>,
    local: &BTreeMap<String, String>,
) -> (Vec<String>, Vec<String>) {
    let mut changed = Vec::new();
    let mut deleted = Vec::new();
    for (dest, before) in installed {
        match local.get(dest) {
            None => deleted.push(dest.clone()),
            Some(hash) if hash != before => changed.push(dest.clone()),
            Some(_) => {}
        }
    }
    (changed, deleted)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OLD: &str = "1111111111111111111111111111111111111111111111111111111111111111";
    const NEW: &str = "2222222222222222222222222222222222222222222222222222222222222222";
    const EDITED: &str = "3333333333333333333333333333333333333333333333333333333333333333";
    const DEST: &str = ".agents/skills/gputw/SKILL.md";

    fn entry(hash: &str) -> Entry {
        Entry {
            dest: DEST.to_owned(),
            source: "SKILL.md".to_owned(),
            sha256: hash.to_owned(),
        }
    }

    fn map(hash: Option<&str>) -> BTreeMap<String, String> {
        hash.map(|hash| (DEST.to_owned(), hash.to_owned()))
            .into_iter()
            .collect()
    }

    /// One file: installed hash, new packaged hash (None when the new version removed it),
    /// local hash (None when missing).
    fn decide(
        installed: Option<&str>,
        new: Option<&str>,
        local: Option<&str>,
        force: &Force,
    ) -> Step {
        let entries: Vec<Entry> = new.map(entry).into_iter().collect();
        let steps = plan(&map(installed), &entries, &map(local), force);
        assert_eq!(steps.len(), 1);
        steps.into_iter().next().unwrap()
    }

    #[test]
    fn unchanged_files_follow_the_new_version() {
        let step = decide(Some(OLD), Some(NEW), Some(OLD), &Force::Nothing);
        assert_eq!(step.action, Action::Update);
        assert_eq!(step.recorded.as_deref(), Some(NEW));
        let same = decide(Some(OLD), Some(OLD), Some(OLD), &Force::Nothing);
        assert_eq!(same.action, Action::Unchanged);
    }

    #[test]
    fn local_changes_are_kept_with_the_old_install_hash() {
        let step = decide(Some(OLD), Some(NEW), Some(EDITED), &Force::Nothing);
        assert_eq!(step.action, Action::KeepChanged);
        assert_eq!(step.recorded.as_deref(), Some(OLD));
        assert!(step.action.kept() && !step.action.writes());
    }

    #[test]
    fn deleted_files_are_not_put_back() {
        let step = decide(Some(OLD), Some(NEW), None, &Force::Nothing);
        assert_eq!(step.action, Action::KeepDeleted);
        assert_eq!(step.recorded.as_deref(), Some(OLD));
    }

    #[test]
    fn files_removed_upstream_are_deleted_only_when_unchanged() {
        let removed = decide(Some(OLD), None, Some(OLD), &Force::Nothing);
        assert_eq!(removed.action, Action::Remove);
        assert_eq!(removed.recorded, None);
        let kept = decide(Some(OLD), None, Some(EDITED), &Force::Nothing);
        assert_eq!(kept.action, Action::KeepRemoved);
        assert_eq!(kept.recorded.as_deref(), Some(OLD));
        let gone = decide(Some(OLD), None, None, &Force::Nothing);
        assert_eq!(gone.action, Action::Forget);
        assert_eq!(gone.recorded, None);
    }

    #[test]
    fn user_files_are_never_touched() {
        let step = decide(None, Some(NEW), Some(EDITED), &Force::Nothing);
        assert_eq!(step.action, Action::KeepUnmanaged);
        assert_eq!(step.recorded, None);
        let identical = decide(None, Some(NEW), Some(NEW), &Force::Nothing);
        assert_eq!(identical.action, Action::Adopt);
        let fresh = decide(None, Some(NEW), None, &Force::Nothing);
        assert_eq!(fresh.action, Action::Install);
        assert_eq!(fresh.recorded.as_deref(), Some(NEW));
    }

    #[test]
    fn force_overwrites_only_the_named_files() {
        let named = Force::Files([DEST.to_owned()].into());
        let other = Force::Files([".agents/skills/gputw/LICENSE".to_owned()].into());
        assert_eq!(
            decide(Some(OLD), Some(NEW), Some(EDITED), &named).action,
            Action::Overwrite
        );
        assert_eq!(
            decide(Some(OLD), Some(NEW), Some(EDITED), &other).action,
            Action::KeepChanged
        );
        assert_eq!(
            decide(Some(OLD), Some(NEW), None, &Force::All).action,
            Action::Overwrite
        );
        assert_eq!(
            decide(Some(OLD), None, Some(EDITED), &Force::All).action,
            Action::ForceRemove
        );
        assert_eq!(
            decide(None, Some(NEW), Some(EDITED), &Force::All).action,
            Action::KeepUnmanaged
        );
        assert_eq!(
            decide(Some(OLD), Some(NEW), Some(EDITED), &Force::All)
                .recorded
                .as_deref(),
            Some(NEW)
        );
    }

    #[test]
    fn recorded_hashes_and_local_changes() {
        let steps = vec![decide(Some(OLD), Some(NEW), Some(EDITED), &Force::Nothing)];
        assert_eq!(recorded(&steps), map(Some(OLD)));
        let (changed, deleted) = local_changes(&map(Some(OLD)), &map(Some(EDITED)));
        assert_eq!((changed, deleted), (vec![DEST.to_owned()], Vec::new()));
        let (changed, deleted) = local_changes(&map(Some(OLD)), &BTreeMap::new());
        assert_eq!((changed, deleted), (Vec::new(), vec![DEST.to_owned()]));
    }
}
```

在 `tray/src/skill/mod.rs` 加入 `pub mod marker;` 與 `pub mod plan;`（依字母順序，`#[cfg(test)] pub mod testing;` 維持在最後）。

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml -- skill::marker skill::plan`
Expected: `marker` 2 個測試與 `plan` 7 個測試 FAIL。

- [ ] **Step 3: 實作**

在 `tray/src/skill/marker.rs` 把 `from_json` 換成：

```rust
    /// `None` for a malformed file or an unknown schema. Entries outside `kind`'s own
    /// locations are dropped, because the file comes from the project.
    pub fn from_json(kind: CopyKind, value: &Value) -> Option<Self> {
        if value["schemaVersion"].as_u64() != Some(SCHEMA_VERSION) {
            return None;
        }
        // Shown verbatim in terminals and the manager window, so only plain versions and
        // commit ids are accepted: no escape sequences or bidirectional controls.
        let version = value["skill"]["version"]
            .as_str()
            .filter(|version| is_version(version))?
            .to_owned();
        let commit = value["skill"]["commit"]
            .as_str()
            .filter(|commit| is_commit(commit))?
            .to_owned();
        let mut agents: Vec<Agent> = value["agents"]
            .as_array()?
            .iter()
            .filter_map(Value::as_str)
            .filter_map(Agent::parse)
            .filter(|agent| agent.copy() == kind)
            .collect();
        agents.sort();
        agents.dedup();
        let files = value["files"]
            .as_object()?
            .iter()
            .filter(|(dest, _)| kind.owns(dest))
            .filter_map(|(dest, hash)| {
                let hash = hash.as_str()?;
                let valid = hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit());
                valid.then(|| (dest.clone(), hash.to_ascii_lowercase()))
            })
            .collect();
        Some(Self {
            version,
            commit,
            agents,
            files,
        })
    }
```

在 `tray/src/skill/plan.rs` 把 `plan` 換成：

```rust
/// `installed` is the marker's destination → hash at install time; `local` holds the hash of
/// every destination that currently exists.
pub fn plan(
    installed: &BTreeMap<String, String>,
    entries: &[Entry],
    local: &BTreeMap<String, String>,
    force: &Force,
) -> Vec<Step> {
    let mut steps = Vec::new();
    for entry in entries {
        let forced = force.covers(&entry.dest);
        let action = match (installed.get(&entry.dest), local.get(&entry.dest)) {
            (Some(_), None) if forced => Action::Overwrite,
            (Some(_), None) => Action::KeepDeleted,
            (Some(_), Some(current)) if *current == entry.sha256 => Action::Unchanged,
            (Some(before), Some(current)) if current == before => Action::Update,
            (Some(_), Some(_)) if forced => Action::Overwrite,
            (Some(_), Some(_)) => Action::KeepChanged,
            (None, None) => Action::Install,
            (None, Some(current)) if *current == entry.sha256 => Action::Adopt,
            // Never installed by us, so not a local change: even --force-all leaves it.
            (None, Some(_)) => Action::KeepUnmanaged,
        };
        let recorded = match action {
            Action::KeepChanged | Action::KeepDeleted => installed.get(&entry.dest).cloned(),
            Action::KeepUnmanaged => None,
            _ => Some(entry.sha256.clone()),
        };
        steps.push(Step {
            dest: entry.dest.clone(),
            action,
            source: Some(entry.source.clone()),
            recorded,
        });
    }
    let current: BTreeSet<&str> = entries.iter().map(|entry| entry.dest.as_str()).collect();
    for (dest, before) in installed {
        if current.contains(dest.as_str()) {
            continue;
        }
        let action = match local.get(dest) {
            None => Action::Forget,
            Some(hash) if hash == before => Action::Remove,
            Some(_) if force.covers(dest) => Action::ForceRemove,
            Some(_) => Action::KeepRemoved,
        };
        steps.push(Step {
            dest: dest.clone(),
            action,
            source: None,
            recorded: (action == Action::KeepRemoved).then(|| before.clone()),
        });
    }
    steps
}
```

- [ ] **Step 4: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml -- skill::marker skill::plan`
Expected: 9 個測試 PASS。

- [ ] **Step 5: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先 fmt）。

```powershell
git add tray/src/skill/mod.rs tray/src/skill/marker.rs tray/src/skill/plan.rs
git commit -m "Decide Skill updates file by file and keep local changes" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 4: 專案資料夾的安全讀寫與專案清單

`ProjectRoot` 是唯一會寫入專案的程式。它先把專案路徑正規化（去掉 `\\?\`），之後每次讀寫都逐段檢查：路徑段不可為空、`.`、`..`，不可含 `\ : * ? " < > |` 或控制字元；每個已存在的路徑段用 `symlink_metadata` 檢查，`file_type().is_symlink()`（Windows 上即 name-surrogate reparse point：符號連結、junction）就拒絕；OneDrive 雲端檔案預留位置之類不是連結的 reparse point 照常讀寫。寫入時逐層建立資料夾，再以 `create_new` 建立暫存檔（名稱上已有任何項目、包括連結時就換下一個名稱），寫完後改名。本地修改的判斷用 `content_hash`：CRLF 視同 LF 後的 SHA-256，因為隊友從 git 取出的副本可能被 `core.autocrlf` 轉成 CRLF。

**Files:**
- Create: `tray/src/skill/files.rs`, `tray/src/skill/projects.rs`
- Modify: `tray/src/skill/mod.rs`, `tray/src/text.rs`

**Interfaces:**
- Consumes: Task 2 的 `sha256::hex_digest`、`TestProject`；第 1 期的 `DataDir::{read_json, write_json}`、`TestDir`、`text::{t, fill}`。
- Produces:
  - `gputw_mcp::skill::files::ProjectRoot`：`open(path: &Path) -> io::Result<ProjectRoot>`（不存在時 `NotFound`）、`path(&self) -> &Path`、`resolve(&self, relative: &str) -> io::Result<PathBuf>`、`read(&self, relative) -> io::Result<Option<Vec<u8>>>`、`hash(&self, relative) -> io::Result<Option<String>>`、`is_dir(&self, relative) -> io::Result<bool>`、`write(&self, relative, bytes: &[u8]) -> io::Result<()>`、`remove(&self, relative) -> io::Result<()>`。`relative` 一律是專案相對路徑、用 `/`。`hash` 回傳 `content_hash`。遇到連結時錯誤種類為 `InvalidInput`、訊息為 `skill_link_refused`。
  - `files::plain(path: &Path) -> PathBuf`（`\\?\C:\x` → `C:\x`；`\\?\UNC\s\x` → `\\s\x`）、`files::content_hash(bytes: &[u8]) -> String`（每個 CRLF 換成 LF 後的小寫十六進位 SHA-256；標記檔記錄與本機比對都用它）。
  - `gputw_mcp::skill::projects::FILE = "skill-projects.json"`、`ProjectEntry { pub path: PathBuf, pub pinned: bool }`、`ProjectList { pub entries: Vec<ProjectEntry> }`：`from_json`、`to_json`、`load(&DataDir)`、`save(&self, &DataDir) -> io::Result<()>`、`find(&self, &Path) -> Option<usize>`、`is_pinned(&self, &Path) -> bool`、`add(&mut self, &Path)`、`set_pinned(&mut self, &Path, bool)`；`same_path(&Path, &Path) -> bool`（不分大小寫、忽略結尾 `\`）。`skill-projects.json` 格式：`{"schemaVersion": 1, "projects": [{"path": "C:\\work\\demo", "pinned": false}]}`。
  - 新字串：`skill_link_refused`。

- [ ] **Step 1: 字串**

在 `tray/src/text.rs` 的 `texts!` 最後加入：

```rust
    skill_link_refused: "{path} 是符號連結或 junction。Skill 安裝不會經由連結寫入。", "{path} is a symbolic link or junction. Skill installation never writes through links.";
```

- [ ] **Step 2: 寫測試與空殼**

建立 `tray/src/skill/files.rs`（`write` 先留空殼）：

```rust
//! Reads and writes inside one project folder. Refuses symbolic links and junctions.

use crate::sha256;
use crate::text::{fill, t};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const FORBIDDEN: &str = "\\:*?\"<>|";

pub struct ProjectRoot {
    root: PathBuf,
}

impl ProjectRoot {
    pub fn open(path: &Path) -> io::Result<Self> {
        let canonical = fs::canonicalize(path)?;
        if !canonical.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotADirectory,
                path.display().to_string(),
            ));
        }
        Ok(Self {
            root: plain(&canonical),
        })
    }

    pub fn path(&self) -> &Path {
        &self.root
    }

    /// The full path of `relative`, after checking that no existing part of it is a link.
    pub fn resolve(&self, relative: &str) -> io::Result<PathBuf> {
        let mut path = self.root.clone();
        let mut exists = true;
        for part in components(relative)? {
            path.push(part);
            if exists {
                exists = inspect(&path)?.is_some();
            }
        }
        Ok(path)
    }

    pub fn read(&self, relative: &str) -> io::Result<Option<Vec<u8>>> {
        let path = self.resolve(relative)?;
        match inspect(&path)? {
            None => Ok(None),
            Some(metadata) if metadata.is_file() => fs::read(&path).map(Some),
            Some(_) => Err(not_a_file(&path)),
        }
    }

    /// `content_hash` of a file, or `None` when it does not exist.
    pub fn hash(&self, relative: &str) -> io::Result<Option<String>> {
        Ok(self.read(relative)?.map(|bytes| content_hash(&bytes)))
    }

    pub fn is_dir(&self, relative: &str) -> io::Result<bool> {
        let path = self.resolve(relative)?;
        Ok(inspect(&path)?.is_some_and(|metadata| metadata.is_dir()))
    }

    /// Creates missing folders one at a time, then replaces the file through a temporary file.
    pub fn write(&self, relative: &str, bytes: &[u8]) -> io::Result<()> {
        let _ = (relative, bytes);
        Err(io::Error::other("not implemented"))
    }

    pub fn remove(&self, relative: &str) -> io::Result<()> {
        let path = self.resolve(relative)?;
        match inspect(&path)? {
            None => Ok(()),
            Some(metadata) if metadata.is_file() => fs::remove_file(&path),
            Some(_) => Err(not_a_file(&path)),
        }
    }
}

/// Lowercase SHA-256 with every CRLF read as LF. Git for Windows (`core.autocrlf`) turns the
/// packaged LF files into CRLF when a teammate checks out a committed Skill copy; that is not a
/// local change.
pub fn content_hash(bytes: &[u8]) -> String {
    let mut normalized = Vec::with_capacity(bytes.len());
    for (index, &byte) in bytes.iter().enumerate() {
        if !(byte == b'\r' && bytes.get(index + 1) == Some(&b'\n')) {
            normalized.push(byte);
        }
    }
    sha256::hex_digest(&normalized)
}

/// Removes the `\\?\` prefix that `canonicalize` adds, keeping UNC paths valid.
pub fn plain(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    match text.strip_prefix(r"\\?\") {
        Some(rest) => PathBuf::from(rest),
        None => path.to_path_buf(),
    }
}

fn components(relative: &str) -> io::Result<Vec<&str>> {
    let parts: Vec<&str> = relative.split('/').collect();
    let valid = parts.iter().all(|part| {
        !part.is_empty()
            && *part != "."
            && *part != ".."
            && !part.ends_with('.')
            && !part.ends_with(' ')
            && part
                .chars()
                .all(|character| !character.is_control() && !FORBIDDEN.contains(character))
    });
    if valid {
        Ok(parts)
    } else {
        Err(invalid(relative))
    }
}

/// `None` when missing (also below a file, where a folder was expected); an error for a
/// symbolic link or junction. On Windows `is_symlink` is true for every name-surrogate reparse
/// point, which covers both, while cloud-file placeholders and other reparse points that are
/// not links stay readable.
fn inspect(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            fill(
                t().skill_link_refused,
                &[("path", &path.display().to_string())],
            ),
        )),
        Ok(metadata) => Ok(Some(metadata)),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

fn invalid(relative: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("Invalid path {relative}"),
    )
}

fn not_a_file(path: &Path) -> io::Error {
    io::Error::new(io::ErrorKind::IsADirectory, path.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skill::testing::TestProject;
    use std::process::Command;

    #[test]
    fn files_are_written_read_hashed_and_removed() {
        let project = TestProject::create();
        let root = ProjectRoot::open(&project.path).unwrap();
        assert!(!root.path().to_string_lossy().starts_with(r"\\?\"));
        root.write(".claude/skills/gputw/guides/a.md", b"one")
            .unwrap();
        let taken = format!(
            ".claude/skills/gputw/guides/.a.md.{}.0.tmp",
            std::process::id()
        );
        project.write(&taken, "already here");
        root.write(".claude/skills/gputw/guides/a.md", b"two")
            .unwrap();
        assert_eq!(project.read(&taken).as_deref(), Some("already here"));
        fs::remove_file(project.file(&taken)).unwrap();
        assert_eq!(
            project.read(".claude/skills/gputw/guides/a.md").as_deref(),
            Some("two")
        );
        assert_eq!(
            root.hash(".claude/skills/gputw/guides/a.md").unwrap(),
            Some(sha256::hex_digest(b"two"))
        );
        assert_eq!(content_hash(b"a\r\nb\r\n"), content_hash(b"a\nb\n"));
        assert_eq!(content_hash(b"a\nb\n"), sha256::hex_digest(b"a\nb\n"));
        assert_ne!(content_hash(b"a\rb"), content_hash(b"ab"));
        root.write(".claude/skills/gputw/guides/a.md", b"two\r\n")
            .unwrap();
        assert_eq!(
            root.hash(".claude/skills/gputw/guides/a.md").unwrap(),
            Some(content_hash(b"two\n"))
        );
        assert!(root.is_dir(".claude/skills/gputw").unwrap());
        let names: Vec<String> = fs::read_dir(project.file(".claude/skills/gputw/guides"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["a.md"]);
        root.remove(".claude/skills/gputw/guides/a.md").unwrap();
        assert_eq!(root.read(".claude/skills/gputw/guides/a.md").unwrap(), None);
        root.remove(".claude/skills/gputw/guides/a.md").unwrap();
    }

    #[test]
    fn traversal_and_device_paths_are_refused() {
        let project = TestProject::create();
        let root = ProjectRoot::open(&project.path).unwrap();
        for relative in [
            "../x.md",
            "a/../../x.md",
            "a//b",
            "C:/x",
            "a\\b",
            "",
            "a/b.",
        ] {
            assert!(root.write(relative, b"x").is_err(), "{relative}");
        }
    }

    #[test]
    fn junctions_are_never_followed() {
        let project = TestProject::create();
        let outside = TestProject::create();
        let status = Command::new("cmd")
            .args(["/D", "/C", "mklink", "/J"])
            .arg(project.file(".claude"))
            .arg(&outside.path)
            .output()
            .unwrap()
            .status;
        assert!(status.success());
        let root = ProjectRoot::open(&project.path).unwrap();
        let error = root
            .write(".claude/skills/gputw/SKILL.md", b"x")
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert!(root.hash(".claude/skills/gputw/SKILL.md").is_err());
        assert_eq!(fs::read_dir(&outside.path).unwrap().count(), 0);
        fs::remove_dir(project.file(".claude")).unwrap();
    }

    #[test]
    fn unc_prefixes_are_kept_valid() {
        assert_eq!(plain(Path::new(r"\\?\C:\work")), Path::new(r"C:\work"));
        assert_eq!(
            plain(Path::new(r"\\?\UNC\server\share\work")),
            Path::new(r"\\server\share\work")
        );
    }
}
```

`junctions_are_never_followed` 用 `cmd /D /C mklink /J` 建立 junction；建立 junction 不需要系統管理員權限，CI 的 `windows-2025` 也能執行。

建立 `tray/src/skill/projects.rs`（`from_json` 先留空殼）：

```rust
//! `skill-projects.json`: project folders with a Skill copy on this computer, and their pins.

use crate::data::DataDir;
use serde_json::{json, Value};
use std::io;
use std::path::{Path, PathBuf};

pub const FILE: &str = "skill-projects.json";
const SCHEMA_VERSION: u64 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectEntry {
    pub path: PathBuf,
    pub pinned: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectList {
    pub entries: Vec<ProjectEntry>,
}

impl ProjectList {
    pub fn from_json(value: &Value) -> Self {
        let _ = value;
        Self::default()
    }

    pub fn to_json(&self) -> Value {
        let projects: Vec<Value> = self
            .entries
            .iter()
            .map(
                |entry| json!({ "path": entry.path.display().to_string(), "pinned": entry.pinned }),
            )
            .collect();
        json!({ "schemaVersion": SCHEMA_VERSION, "projects": projects })
    }

    pub fn load(dir: &DataDir) -> Self {
        dir.read_json(FILE)
            .map(|value| Self::from_json(&value))
            .unwrap_or_default()
    }

    pub fn save(&self, dir: &DataDir) -> io::Result<()> {
        dir.write_json(FILE, &self.to_json())
    }

    pub fn find(&self, path: &Path) -> Option<usize> {
        self.entries
            .iter()
            .position(|entry| same_path(&entry.path, path))
    }

    pub fn is_pinned(&self, path: &Path) -> bool {
        self.find(path)
            .is_some_and(|index| self.entries[index].pinned)
    }

    /// Adds an unpinned entry unless the folder is already listed.
    pub fn add(&mut self, path: &Path) {
        if self.find(path).is_none() {
            self.entries.push(ProjectEntry {
                path: path.to_path_buf(),
                pinned: false,
            });
            self.entries
                .sort_by_key(|entry| entry.path.to_string_lossy().to_lowercase());
        }
    }

    pub fn set_pinned(&mut self, path: &Path, pinned: bool) {
        self.add(path);
        if let Some(index) = self.find(path) {
            self.entries[index].pinned = pinned;
        }
    }
}

/// Windows paths compare without regard to case or a trailing separator.
pub fn same_path(first: &Path, second: &Path) -> bool {
    let normalize = |path: &Path| path.to_string_lossy().trim_end_matches('\\').to_lowercase();
    normalize(first) == normalize(second)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::TestDir;

    #[test]
    fn projects_round_trip_and_keep_pins() {
        let test = TestDir::create();
        let mut list = ProjectList::default();
        list.add(Path::new(r"C:\work\b"));
        list.add(Path::new(r"C:\work\A"));
        list.add(Path::new(r"c:\WORK\a\"));
        list.set_pinned(Path::new(r"C:\work\b"), true);
        list.save(&test.dir).unwrap();
        let loaded = ProjectList::load(&test.dir);
        assert_eq!(loaded, list);
        assert_eq!(loaded.entries.len(), 2);
        assert_eq!(loaded.entries[0].path, Path::new(r"C:\work\A"));
        assert!(loaded.is_pinned(Path::new(r"c:\work\B")));
        assert!(!loaded.is_pinned(Path::new(r"C:\work\A")));
    }

    #[test]
    fn relative_and_malformed_entries_are_dropped() {
        let list = ProjectList::from_json(&json!({ "projects": [
            { "path": "relative\\folder" },
            { "pinned": true },
            { "path": "C:\\ok", "pinned": "yes" },
        ]}));
        assert_eq!(
            list.entries,
            [ProjectEntry {
                path: PathBuf::from(r"C:\ok"),
                pinned: false
            }]
        );
        assert_eq!(
            ProjectList::from_json(&json!("bad")),
            ProjectList::default()
        );
    }
}
```

在 `tray/src/skill/mod.rs` 加入 `pub mod files;` 與 `pub mod projects;`（依字母順序）。

- [ ] **Step 3: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml -- skill::files skill::projects`
Expected: `files_are_written_read_hashed_and_removed`、`junctions_are_never_followed`、`projects_round_trip_and_keep_pins`、`relative_and_malformed_entries_are_dropped` FAIL。

- [ ] **Step 4: 實作**

在 `tray/src/skill/files.rs` 把 `write` 換成：

```rust
    /// Creates missing folders one at a time, then replaces the file through a temporary file.
    pub fn write(&self, relative: &str, bytes: &[u8]) -> io::Result<()> {
        let parts = components(relative)?;
        let Some((name, folders)) = parts.split_last() else {
            return Err(invalid(relative));
        };
        let mut folder = self.root.clone();
        for part in folders {
            folder.push(part);
            if inspect(&folder)?.is_none() {
                if let Err(error) = fs::create_dir(&folder) {
                    if error.kind() != io::ErrorKind::AlreadyExists {
                        return Err(error);
                    }
                }
            }
            if !inspect(&folder)?.is_some_and(|metadata| metadata.is_dir()) {
                return Err(io::Error::new(
                    io::ErrorKind::NotADirectory,
                    folder.display().to_string(),
                ));
            }
        }
        let target = folder.join(name);
        if inspect(&target)?.is_some_and(|metadata| !metadata.is_file()) {
            return Err(not_a_file(&target));
        }
        // `create_new` fails when anything, a planted link included, already has the name,
        // so the temporary file is never opened through a link.
        let mut attempt = 0u32;
        let (temporary, mut file) = loop {
            let temporary = folder.join(format!(".{name}.{}.{attempt}.tmp", std::process::id()));
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temporary)
            {
                Ok(file) => break (temporary, file),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists && attempt < 100 => {
                    attempt += 1;
                }
                Err(error) => return Err(error),
            }
        };
        let written = file.write_all(bytes).and_then(|()| file.sync_all());
        drop(file);
        written
            .and_then(|()| fs::rename(&temporary, &target))
            .inspect_err(|_| {
                let _ = fs::remove_file(&temporary);
            })
    }
```

在 `tray/src/skill/projects.rs` 把 `from_json` 換成：

```rust
    pub fn from_json(value: &Value) -> Self {
        let mut list = Self::default();
        for item in value["projects"].as_array().into_iter().flatten() {
            let Some(path) = item["path"].as_str().map(PathBuf::from) else {
                continue;
            };
            if path.is_absolute() && list.find(&path).is_none() {
                list.entries.push(ProjectEntry {
                    path,
                    pinned: item["pinned"].as_bool().unwrap_or(false),
                });
            }
        }
        list
    }
```

- [ ] **Step 5: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml -- skill::files skill::projects`
Expected: 6 個測試 PASS。若 `junctions_are_never_followed` 在 `assert!(status.success())` 失敗，表示所在磁碟不是 NTFS；改把 `TEMP` 指到 NTFS 磁碟再跑。

- [ ] **Step 6: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先 fmt）。

```powershell
git add tray/src/text.rs tray/src/skill/mod.rs tray/src/skill/files.rs tray/src/skill/projects.rs
git commit -m "Write Skill files only inside the project and never through links" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 5: 本地修改的差異

`skill diff` 用的 unified diff。行比較用最長共同子序列（先去掉相同的開頭與結尾）；剩下的部分超過 4,000,000 格時改成「整段刪除再整段新增」，避免大檔案耗盡記憶體。非 UTF-8 檔案只回報「Binary files … differ」。

**Files:**
- Create: `tray/src/skill/diff.rs`
- Modify: `tray/src/skill/mod.rs`

**Interfaces:**
- Consumes: 無。
- Produces: `gputw_mcp::skill::diff::unified(old_label: &str, new_label: &str, old: &[u8], new: &[u8]) -> String`（兩邊行相同時回傳空字串；每個區塊有 3 行上下文；行尾 `\r\n` 與 `\n` 視為相同）。

- [ ] **Step 1: 寫測試與空殼**

建立 `tray/src/skill/diff.rs`（`unified` 先留空殼；其他私有函式在這一步就完整寫好，紅燈階段會有 dead code 警告，屬正常）：

```rust
//! Line differences between a local file and the packaged version, in unified format.

use std::fmt::Write;

const CONTEXT: usize = 3;
/// Above this many table cells the changed region is shown as one removal and one addition.
const MAX_CELLS: usize = 4_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line<'a> {
    Same(&'a str),
    Removed(&'a str),
    Added(&'a str),
}

/// An empty string when both sides have the same lines.
pub fn unified(old_label: &str, new_label: &str, old: &[u8], new: &[u8]) -> String {
    let _ = (old_label, new_label, old, new);
    String::new()
}

fn compare<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<Line<'a>> {
    let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let suffix = old[prefix..]
        .iter()
        .rev()
        .zip(new[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let mut lines: Vec<Line<'a>> = old[..prefix].iter().copied().map(Line::Same).collect();
    lines.extend(middle(
        &old[prefix..old.len() - suffix],
        &new[prefix..new.len() - suffix],
    ));
    lines.extend(old[old.len() - suffix..].iter().copied().map(Line::Same));
    lines
}

/// Longest common subsequence over the lines that differ.
fn middle<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<Line<'a>> {
    let columns = new.len() + 1;
    if (old.len() + 1).saturating_mul(columns) > MAX_CELLS {
        let removed = old.iter().copied().map(Line::Removed);
        return removed
            .chain(new.iter().copied().map(Line::Added))
            .collect();
    }
    let mut lengths = vec![0u32; (old.len() + 1) * columns];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            lengths[i * columns + j] = if old[i] == new[j] {
                lengths[(i + 1) * columns + j + 1] + 1
            } else {
                lengths[(i + 1) * columns + j].max(lengths[i * columns + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut lines = Vec::new();
    while i < old.len() && j < new.len() {
        if old[i] == new[j] {
            lines.push(Line::Same(old[i]));
            i += 1;
            j += 1;
        } else if lengths[(i + 1) * columns + j] >= lengths[i * columns + j + 1] {
            lines.push(Line::Removed(old[i]));
            i += 1;
        } else {
            lines.push(Line::Added(new[j]));
            j += 1;
        }
    }
    lines.extend(old[i..].iter().copied().map(Line::Removed));
    lines.extend(new[j..].iter().copied().map(Line::Added));
    lines
}

/// Ranges of `lines` to print, each change with up to three lines of context.
fn hunks(lines: &[Line]) -> Vec<(usize, usize)> {
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if matches!(line, Line::Same(_)) {
            continue;
        }
        let start = index.saturating_sub(CONTEXT);
        let end = (index + 1 + CONTEXT).min(lines.len());
        match ranges.last_mut() {
            Some(last) if start <= last.1 => last.1 = end,
            _ => ranges.push((start, end)),
        }
    }
    ranges
}

/// Lines on the old side and on the new side.
fn counts(lines: &[Line]) -> (usize, usize) {
    let old = lines
        .iter()
        .filter(|line| !matches!(line, Line::Added(_)))
        .count();
    let new = lines
        .iter()
        .filter(|line| !matches!(line, Line::Removed(_)))
        .count();
    (old, new)
}

fn range(before: usize, count: usize) -> String {
    match count {
        0 => format!("{before},0"),
        1 => format!("{}", before + 1),
        _ => format!("{},{count}", before + 1),
    }
}

#[cfg(test)]
mod tests {
    use super::unified;

    #[test]
    fn identical_files_have_no_diff() {
        assert_eq!(unified("a", "b", b"x\ny\n", b"x\r\ny"), "");
    }

    #[test]
    fn changes_show_three_lines_of_context() {
        let old = "1\n2\n3\n4\n5\n6\n7\n8\n9\n";
        let new = "1\n2\n3\n4\nfive\n6\n7\n8\n9\n";
        assert_eq!(
            unified("local", "package", old.as_bytes(), new.as_bytes()),
            "--- local\n+++ package\n@@ -2,7 +2,7 @@\n 2\n 3\n 4\n-5\n+five\n 6\n 7\n 8\n"
        );
    }

    #[test]
    fn distant_changes_get_separate_hunks_and_insertions_count_from_zero() {
        let old = "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\n";
        let new = "new\na\nb\nc\nd\ne\nf\ng\nh\ni\n";
        assert_eq!(
            unified("l", "p", old.as_bytes(), new.as_bytes()),
            "--- l\n+++ p\n@@ -1,3 +1,4 @@\n+new\n a\n b\n c\n@@ -7,4 +8,3 @@\n g\n h\n i\n-j\n"
        );
        assert_eq!(
            unified("l", "p", b"", b"x\n"),
            "--- l\n+++ p\n@@ -0,0 +1 @@\n+x\n"
        );
    }

    #[test]
    fn binary_files_are_not_shown() {
        assert_eq!(
            unified("l", "p", &[0xff, 0xfe], b"text"),
            "Binary files l and p differ\n"
        );
    }
}
```

在 `tray/src/skill/mod.rs` 加入 `pub mod diff;`（依字母順序）。

- [ ] **Step 2: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml -- skill::diff`
Expected: `changes_show_three_lines_of_context`、`distant_changes_get_separate_hunks_and_insertions_count_from_zero`、`binary_files_are_not_shown` FAIL；`identical_files_have_no_diff` PASS。

- [ ] **Step 3: 實作**

把 `unified` 換成：

```rust
/// An empty string when both sides have the same lines.
pub fn unified(old_label: &str, new_label: &str, old: &[u8], new: &[u8]) -> String {
    let (Ok(old), Ok(new)) = (std::str::from_utf8(old), std::str::from_utf8(new)) else {
        return format!("Binary files {old_label} and {new_label} differ\n");
    };
    let old: Vec<&str> = old.lines().collect();
    let new: Vec<&str> = new.lines().collect();
    let lines = compare(&old, &new);
    let mut output = String::new();
    for (start, end) in hunks(&lines) {
        if output.is_empty() {
            let _ = writeln!(output, "--- {old_label}\n+++ {new_label}");
        }
        let (old_before, new_before) = counts(&lines[..start]);
        let (old_count, new_count) = counts(&lines[start..end]);
        let _ = writeln!(
            output,
            "@@ -{} +{} @@",
            range(old_before, old_count),
            range(new_before, new_count)
        );
        for line in &lines[start..end] {
            let _ = match line {
                Line::Same(text) => writeln!(output, " {text}"),
                Line::Removed(text) => writeln!(output, "-{text}"),
                Line::Added(text) => writeln!(output, "+{text}"),
            };
        }
    }
    output
}
```

- [ ] **Step 4: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml -- skill::diff`
Expected: 4 個測試 PASS。

- [ ] **Step 5: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先 fmt）。

```powershell
git add tray/src/skill/mod.rs tray/src/skill/diff.rs
git commit -m "Show local Skill changes as a unified diff" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 6: 安裝、更新、狀態、差異與釘選

`SkillService` 把前面的模組組起來。每個 Skill 副本先「準備」（讀本機雜湊、算出 `Step`、讀出並驗證所有要寫入的套件檔案），全部副本都準備好之後才開始寫入；套件檔案遺失或被改過、`--force` 指定了不存在的檔案、任何副本的資料夾沒有標記檔、或專案的 Skill 副本來自較新的套件時，專案裡什麼都不會改。標記檔在該副本的所有檔案寫完後才改寫。寫入中途失敗（檔案被鎖住、磁碟已滿）時，標記檔只記錄已完成的步驟，其餘檔案沿用舊的記錄，之後再執行 `skill update` 就能補完，不會留下沒有標記檔、本程式再也不肯處理的資料夾。

「可更新」只在套件內的 Skill 版本**較新**時成立。標記檔會提交到 git（規格 5.4），用較舊套件的隊友不會看到「可更新」，`skill update` 也會以 `SkillError::Newer` 拒絕降版（`--force-all` 才會換回這個套件的版本），所以 `skill update --all` 與「全部更新」不會把整個團隊的 Skill 悄悄降回舊版。

每個副本準備時都讀出並驗證全部套件檔案，用 `content_hash`（CRLF 視同 LF）當作新版雜湊。`Bundle.files` 的原始雜湊只用來驗證套件完整性。

**Files:**
- Create: `tray/src/skill/engine.rs`
- Modify: `tray/src/skill/mod.rs`, `tray/src/text.rs`

**Interfaces:**
- Consumes: Task 2-5 的全部介面；第 1 期的 `DataDir`、`TestDir`、`text::{t, fill, Text, EN}`。
- Produces（`gputw_mcp::skill::engine`）：
  - `SkillError { Missing(PathBuf), NotInstalled(PathBuf), Unmanaged(PathBuf), Marker(PathBuf), Newer(PathBuf), Bundle(String), UnknownFile(String), Io(io::Error) }`，`Display` 用介面語言字串。`Newer`：專案的 Skill 副本版本比套件內的新，沒有 `--force-all` 時拒絕更新。
  - `SkillState { Latest, UpdateAvailable, LocalChanges, Pinned }`：`as_str(self)`（`latest`／`update-available`／`local-changes`／`pinned`）、`label(self, &Text) -> &'static str`（最新／可更新／有本地修改／已釘選）。
  - `CopyStatus { pub kind, pub agents, pub version, pub commit, pub update_available: bool, pub newer_than_package: bool, pub changed: Vec<String>, pub deleted: Vec<String> }`（`update_available`：套件版本較新；`newer_than_package`：副本版本較新）、`ProjectStatus { pub path: PathBuf, pub pinned: bool, pub copies: Vec<CopyStatus> }`：`state(&self) -> SkillState`（釘選優先，其次可更新、有本地修改、最新）、`agents(&self) -> Vec<Agent>`、`version_label(&self, &Text) -> String`（例如「1.4.0（3 個檔案保留本地修改）」）。
  - `CopyResult { Installed, AlreadyInstalled, Updated }`（`as_str`：`installed`／`already-installed`／`updated`）、`CopyReport { pub kind, pub agents, pub result, pub steps: Vec<Step> }`（`files(&self, actions: &[Action]) -> Vec<&str>`）、`ProjectReport { pub path, pub version, pub copies }`（`kept(&self) -> Vec<String>`、`deleted(&self) -> Vec<String>`）、`BulkUpdate { pub updated: Vec<ProjectReport>, pub failed: Vec<(PathBuf, SkillError)>, pub skipped: Vec<PathBuf> }`、`FileDiff { pub path: String, pub diff: String }`。
  - `SkillService<'a> { pub bundle: &'a Bundle, pub dir: &'a DataDir }`：
    - `install(&self, project: &Path, agents: &[Agent]) -> Result<ProjectReport, SkillError>`
    - `update(&self, project: &Path, force: &Force) -> Result<ProjectReport, SkillError>`（釘選的專案也會更新；副本較新時除非 `Force::All` 否則回傳 `Newer`；`--force` 指到 `KeepUnmanaged` 的目的地時回傳 `UnknownFile`）
    - `update_all(&self, force: &Force) -> BulkUpdate`（略過釘選；`Newer` 的專案列在 `failed`）
    - `status(&self, project: &Path) -> Result<ProjectStatus, SkillError>`
    - `statuses(&self) -> Vec<(PathBuf, Result<ProjectStatus, SkillError>)>`
    - `projects(&self) -> Vec<ProjectEntry>`（先移除不存在或沒有標記檔的項目）
    - `set_pinned(&self, project: &Path, pinned: bool) -> Result<PathBuf, SkillError>`
    - `diff(&self, project: &Path, file: Option<&str>) -> Result<(PathBuf, Vec<FileDiff>), SkillError>`
  - 新字串：`skill_folder_missing`、`skill_not_installed`、`skill_unmanaged`、`skill_marker_invalid`、`skill_newer_copy`、`skill_bundle_damaged`、`skill_unknown_file`、`skill_state_latest`、`skill_state_update`、`skill_state_changes`、`skill_state_pinned`、`skill_version_changes`。

- [ ] **Step 1: 字串**

在 `tray/src/text.rs` 的 `texts!` 最後加入：

```rust
    skill_folder_missing: "找不到資料夾：{path}", "Folder not found: {path}";
    skill_not_installed: "{path} 沒有由 GPUtw MCP 安裝的 Skill 副本。", "{path} has no Skill copy installed by GPUtw MCP.";
    skill_unmanaged: "{path} 已經存在，但裡面沒有 .gputw-skill.json，不是 GPUtw MCP 安裝的 Skill 副本，所以不會覆蓋。請先移走這個資料夾，或改裝到其他專案。", "{path} already exists without a .gputw-skill.json file, so it is not a Skill copy installed by GPUtw MCP and will not be overwritten. Move the folder away first, or install into another project.";
    skill_marker_invalid: "無法讀取 {path}，或它來自較新版本的 GPUtw MCP，所以這個 Skill 副本維持不變。", "Could not read {path}, or it comes from a newer GPUtw MCP, so this Skill copy was left unchanged.";
    skill_newer_copy: "{path} 的 Skill 副本來自較新的 GPUtw MCP 套件，這個套件的 Skill 比較舊，所以沒有更新。請改用較新的套件；若確定要換回這個版本，加上 --force-all。", "The Skill copy in {path} comes from a newer GPUtw MCP package and this package has an older Skill, so it was not updated. Use the newer package, or add --force-all to go back to this version.";
    skill_bundle_damaged: "套件內的 Skill 檔案遺失或已被修改：{path}。請重新解壓縮完整的 GPUtw-MCP 套件。", "A packaged Skill file is missing or modified: {path}. Extract the complete GPUtw-MCP package again.";
    skill_unknown_file: "{path} 不是這個專案中由 GPUtw MCP 管理的 Skill 檔案。請使用 skill status 列出的路徑。", "{path} is not a Skill file that GPUtw MCP manages in this project. Use a path listed by skill status.";
    skill_state_latest: "最新", "Up to date";
    skill_state_update: "可更新", "Update available";
    skill_state_changes: "有本地修改", "Local changes";
    skill_state_pinned: "已釘選", "Pinned";
    skill_version_changes: "{version}（{count} 個檔案保留本地修改）", "{version} ({count} files keep local changes)";
```

- [ ] **Step 2: 寫測試與空殼**

建立 `tray/src/skill/engine.rs`（`SkillService` 的方法先留空殼）：

```rust
//! Install, update and inspect Skill copies in project folders.

use crate::data::DataDir;
use crate::skill::bundle::{version_parts, Bundle};
use crate::skill::diff;
use crate::skill::files::{content_hash, ProjectRoot};
use crate::skill::layout::{copies_for, Agent, CopyKind};
use crate::skill::marker::Marker;
use crate::skill::plan::{self, Action, Force, Step};
use crate::skill::projects::{ProjectEntry, ProjectList};
use crate::text::{fill, t, Text};
use std::collections::BTreeMap;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum SkillError {
    /// The project folder does not exist.
    Missing(PathBuf),
    /// The folder has no Skill copy installed by GPUtw MCP.
    NotInstalled(PathBuf),
    /// A copy's folder exists without a marker file, so it is not ours.
    Unmanaged(PathBuf),
    /// A marker file exists but cannot be read.
    Marker(PathBuf),
    /// The project's copy comes from a newer package; updating would downgrade it.
    Newer(PathBuf),
    /// A packaged file is missing or does not match its pinned hash.
    Bundle(String),
    /// `--force` named a file this project does not manage.
    UnknownFile(String),
    Io(io::Error),
}

impl fmt::Display for SkillError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = t();
        let shown =
            |template: &str, path: &Path| fill(template, &[("path", &path.display().to_string())]);
        let message = match self {
            SkillError::Missing(path) => shown(text.skill_folder_missing, path),
            SkillError::NotInstalled(path) => shown(text.skill_not_installed, path),
            SkillError::Unmanaged(path) => shown(text.skill_unmanaged, path),
            SkillError::Marker(path) => shown(text.skill_marker_invalid, path),
            SkillError::Newer(path) => shown(text.skill_newer_copy, path),
            SkillError::Bundle(path) => fill(text.skill_bundle_damaged, &[("path", path)]),
            SkillError::UnknownFile(path) => fill(text.skill_unknown_file, &[("path", path)]),
            SkillError::Io(error) => error.to_string(),
        };
        formatter.write_str(&message)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillState {
    Latest,
    UpdateAvailable,
    LocalChanges,
    Pinned,
}

impl SkillState {
    pub fn as_str(self) -> &'static str {
        match self {
            SkillState::Latest => "latest",
            SkillState::UpdateAvailable => "update-available",
            SkillState::LocalChanges => "local-changes",
            SkillState::Pinned => "pinned",
        }
    }

    pub fn label(self, text: &Text) -> &'static str {
        match self {
            SkillState::Latest => text.skill_state_latest,
            SkillState::UpdateAvailable => text.skill_state_update,
            SkillState::LocalChanges => text.skill_state_changes,
            SkillState::Pinned => text.skill_state_pinned,
        }
    }
}

#[derive(Clone, Debug)]
pub struct CopyStatus {
    pub kind: CopyKind,
    pub agents: Vec<Agent>,
    pub version: String,
    pub commit: String,
    /// The packaged Skill is newer than this copy.
    pub update_available: bool,
    /// This copy is newer than the packaged Skill (installed by a newer package).
    pub newer_than_package: bool,
    pub changed: Vec<String>,
    pub deleted: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct ProjectStatus {
    pub path: PathBuf,
    pub pinned: bool,
    pub copies: Vec<CopyStatus>,
}

impl ProjectStatus {
    /// Pinned projects are never shown as updatable.
    pub fn state(&self) -> SkillState {
        if self.pinned {
            SkillState::Pinned
        } else if self.copies.iter().any(|copy| copy.update_available) {
            SkillState::UpdateAvailable
        } else if self.copies.iter().any(|copy| !copy.changed.is_empty()) {
            SkillState::LocalChanges
        } else {
            SkillState::Latest
        }
    }

    pub fn agents(&self) -> Vec<Agent> {
        self.copies
            .iter()
            .flat_map(|copy| copy.agents.iter().copied())
            .collect()
    }

    /// For example "1.4.0（3 個檔案保留本地修改）".
    pub fn version_label(&self, text: &Text) -> String {
        let mut versions: Vec<&str> = self
            .copies
            .iter()
            .map(|copy| copy.version.as_str())
            .collect();
        versions.sort_unstable();
        versions.dedup();
        let version = versions.join(" / ");
        let changed: usize = self.copies.iter().map(|copy| copy.changed.len()).sum();
        if changed == 0 {
            version
        } else {
            fill(
                text.skill_version_changes,
                &[("version", &version), ("count", &changed.to_string())],
            )
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyResult {
    Installed,
    AlreadyInstalled,
    Updated,
}

impl CopyResult {
    pub fn as_str(self) -> &'static str {
        match self {
            CopyResult::Installed => "installed",
            CopyResult::AlreadyInstalled => "already-installed",
            CopyResult::Updated => "updated",
        }
    }
}

#[derive(Clone, Debug)]
pub struct CopyReport {
    pub kind: CopyKind,
    pub agents: Vec<Agent>,
    pub result: CopyResult,
    pub steps: Vec<Step>,
}

impl CopyReport {
    pub fn files(&self, actions: &[Action]) -> Vec<&str> {
        self.steps
            .iter()
            .filter(|step| actions.contains(&step.action))
            .map(|step| step.dest.as_str())
            .collect()
    }
}

#[derive(Clone, Debug)]
pub struct ProjectReport {
    pub path: PathBuf,
    pub version: String,
    pub copies: Vec<CopyReport>,
}

impl ProjectReport {
    /// Files that keep a local change.
    pub fn kept(&self) -> Vec<String> {
        self.collect(&[
            Action::KeepChanged,
            Action::KeepRemoved,
            Action::KeepUnmanaged,
        ])
    }

    /// Installed files the user deleted, which were not put back.
    pub fn deleted(&self) -> Vec<String> {
        self.collect(&[Action::KeepDeleted])
    }

    fn collect(&self, actions: &[Action]) -> Vec<String> {
        self.copies
            .iter()
            .flat_map(|copy| copy.files(actions))
            .map(str::to_owned)
            .collect()
    }
}

pub struct BulkUpdate {
    pub updated: Vec<ProjectReport>,
    pub failed: Vec<(PathBuf, SkillError)>,
    pub skipped: Vec<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDiff {
    pub path: String,
    pub diff: String,
}

/// A copy whose writes stopped after `done` steps.
struct Interrupted {
    done: usize,
    error: SkillError,
}

/// Planned steps for one copy, with the packaged bytes each write needs.
struct Prepared {
    kind: CopyKind,
    marker: Option<Marker>,
    steps: Vec<Step>,
    contents: BTreeMap<String, Vec<u8>>,
}

pub struct SkillService<'a> {
    pub bundle: &'a Bundle,
    pub dir: &'a DataDir,
}

impl SkillService<'_> {
    pub fn install(&self, project: &Path, agents: &[Agent]) -> Result<ProjectReport, SkillError> {
        let _ = (project, agents);
        Err(SkillError::Io(io::Error::other("not implemented")))
    }

    pub fn update(&self, project: &Path, force: &Force) -> Result<ProjectReport, SkillError> {
        let _ = (project, force);
        Err(SkillError::Io(io::Error::other("not implemented")))
    }

    pub fn update_all(&self, force: &Force) -> BulkUpdate {
        let _ = force;
        BulkUpdate {
            updated: Vec::new(),
            failed: Vec::new(),
            skipped: Vec::new(),
        }
    }

    pub fn status(&self, project: &Path) -> Result<ProjectStatus, SkillError> {
        let _ = project;
        Err(SkillError::Io(io::Error::other("not implemented")))
    }

    pub fn statuses(&self) -> Vec<(PathBuf, Result<ProjectStatus, SkillError>)> {
        Vec::new()
    }

    pub fn projects(&self) -> Vec<ProjectEntry> {
        Vec::new()
    }

    pub fn set_pinned(&self, project: &Path, pinned: bool) -> Result<PathBuf, SkillError> {
        let _ = (project, pinned);
        Err(SkillError::Io(io::Error::other("not implemented")))
    }

    pub fn diff(
        &self,
        project: &Path,
        file: Option<&str>,
    ) -> Result<(PathBuf, Vec<FileDiff>), SkillError> {
        let _ = (project, file);
        Err(SkillError::Io(io::Error::other("not implemented")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::TestDir;
    use crate::skill::testing::{TestBundle, TestProject};
    use std::fs;

    const V1: [(&str, &str); 4] = [
        ("SKILL.md", "skill v1"),
        ("LICENSE", "license"),
        ("guides/a.md", "a v1"),
        ("commands/gputw-debug.md", "debug v1"),
    ];
    const V2: [(&str, &str); 4] = [
        ("SKILL.md", "skill v2"),
        ("LICENSE", "license"),
        ("guides/b.md", "b v2"),
        ("commands/gputw-debug.md", "debug v2"),
    ];

    struct Setup {
        data: TestDir,
        project: TestProject,
    }

    impl Setup {
        fn new() -> Self {
            Self {
                data: TestDir::create(),
                project: TestProject::create(),
            }
        }

        fn service<'a>(&'a self, bundle: &'a TestBundle) -> SkillService<'a> {
            SkillService {
                bundle: &bundle.bundle,
                dir: &self.data.dir,
            }
        }

        fn marker(&self, kind: CopyKind) -> Marker {
            let text = self.project.read(&kind.marker_path()).unwrap();
            Marker::from_json(kind, &serde_json::from_str(&text).unwrap()).unwrap()
        }
    }

    #[test]
    fn install_places_both_copies_and_claude_commands() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let report = setup
            .service(&v1)
            .install(&setup.project.path, &Agent::ALL)
            .unwrap();
        assert_eq!(report.copies.len(), 2);
        assert!(report
            .copies
            .iter()
            .all(|copy| copy.result == CopyResult::Installed));
        let project = &setup.project;
        assert_eq!(
            project.read(".claude/skills/gputw/SKILL.md").as_deref(),
            Some("skill v1")
        );
        assert_eq!(
            project.read(".claude/commands/gputw-debug.md").as_deref(),
            Some("debug v1")
        );
        assert_eq!(
            project.read(".agents/skills/gputw/guides/a.md").as_deref(),
            Some("a v1")
        );
        assert_eq!(project.read(".agents/commands/gputw-debug.md"), None);
        let claude = setup.marker(CopyKind::Claude);
        assert_eq!(claude.agents, [Agent::Claude]);
        assert!(claude.files.contains_key(".claude/commands/gputw-debug.md"));
        assert_eq!(
            setup.marker(CopyKind::Agents).agents,
            [Agent::Codex, Agent::Gemini]
        );
        let listed = setup.service(&v1).projects();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].path, report.path);
    }

    #[test]
    fn existing_folders_without_a_marker_are_never_touched() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        setup
            .project
            .write(".agents/skills/gputw/SKILL.md", "my own clone");
        let error = setup
            .service(&v1)
            .install(&setup.project.path, &Agent::ALL)
            .unwrap_err();
        assert!(matches!(error, SkillError::Unmanaged(_)));
        assert_eq!(setup.project.read(".claude/skills/gputw/SKILL.md"), None);
        assert_eq!(
            setup
                .project
                .read(".agents/skills/gputw/SKILL.md")
                .as_deref(),
            Some("my own clone")
        );
        assert!(setup.service(&v1).projects().is_empty());
    }

    #[test]
    fn installing_again_only_adds_agent_names() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let service = setup.service(&v1);
        service
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        setup
            .project
            .write(".agents/skills/gputw/SKILL.md", "edited");
        let again = service
            .install(&setup.project.path, &[Agent::Gemini])
            .unwrap();
        assert_eq!(again.copies[0].result, CopyResult::AlreadyInstalled);
        assert_eq!(
            setup.marker(CopyKind::Agents).agents,
            [Agent::Codex, Agent::Gemini]
        );
        assert_eq!(
            setup
                .project
                .read(".agents/skills/gputw/SKILL.md")
                .as_deref(),
            Some("edited")
        );
    }

    #[test]
    fn updates_keep_local_changes_and_deletions() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let v2 = TestBundle::create("1.4.0", &V2);
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Claude])
            .unwrap();
        let project = &setup.project;
        project.write(".claude/skills/gputw/SKILL.md", "my notes");
        fs::remove_file(project.file(".claude/commands/gputw-debug.md")).unwrap();
        project.write(".claude/skills/gputw/guides/mine.md", "user file");

        let status = setup.service(&v2).status(&project.path).unwrap();
        assert_eq!(status.state(), SkillState::UpdateAvailable);
        assert_eq!(status.copies[0].changed, [".claude/skills/gputw/SKILL.md"]);
        assert_eq!(
            status.copies[0].deleted,
            [".claude/commands/gputw-debug.md"]
        );

        let report = setup
            .service(&v2)
            .update(&project.path, &Force::Nothing)
            .unwrap();
        assert_eq!(report.kept(), [".claude/skills/gputw/SKILL.md"]);
        assert_eq!(report.deleted(), [".claude/commands/gputw-debug.md"]);
        assert_eq!(
            project.read(".claude/skills/gputw/SKILL.md").as_deref(),
            Some("my notes")
        );
        assert_eq!(project.read(".claude/commands/gputw-debug.md"), None);
        assert_eq!(
            project
                .read(".claude/skills/gputw/commands/gputw-debug.md")
                .as_deref(),
            Some("debug v2")
        );
        assert_eq!(project.read(".claude/skills/gputw/guides/a.md"), None);
        assert_eq!(
            project.read(".claude/skills/gputw/guides/b.md").as_deref(),
            Some("b v2")
        );
        assert_eq!(
            project
                .read(".claude/skills/gputw/guides/mine.md")
                .as_deref(),
            Some("user file")
        );

        let marker = setup.marker(CopyKind::Claude);
        assert_eq!(marker.version, "1.4.0");
        assert_eq!(
            marker.files[".claude/skills/gputw/SKILL.md"],
            content_hash(b"skill v1")
        );
        let after = setup.service(&v2).status(&project.path).unwrap();
        assert_eq!(after.state(), SkillState::LocalChanges);
        assert_eq!(
            after.version_label(&crate::text::EN),
            "1.4.0 (1 files keep local changes)"
        );
    }

    #[test]
    fn force_overwrites_named_files_and_rejects_unknown_ones() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let v2 = TestBundle::create("1.4.0", &V2);
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        setup
            .project
            .write(".agents/skills/gputw/SKILL.md", "my notes");
        let unknown = Force::Files(["SKILL.md".to_owned()].into());
        assert!(matches!(
            setup.service(&v2).update(&setup.project.path, &unknown),
            Err(SkillError::UnknownFile(_))
        ));
        assert_eq!(setup.marker(CopyKind::Agents).version, "1.3.0");
        let named = Force::Files([".agents/skills/gputw/SKILL.md".to_owned()].into());
        let report = setup
            .service(&v2)
            .update(&setup.project.path, &named)
            .unwrap();
        assert!(report.kept().is_empty());
        assert_eq!(
            setup
                .project
                .read(".agents/skills/gputw/SKILL.md")
                .as_deref(),
            Some("skill v2")
        );
        let status = setup.service(&v2).status(&setup.project.path).unwrap();
        assert_eq!(status.state(), SkillState::Latest);
    }

    #[test]
    fn damaged_bundles_change_nothing() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let v2 = TestBundle::create("1.4.0", &V2);
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        fs::write(v2.bundle.root.join(r"guides\b.md"), "tampered").unwrap();
        assert!(matches!(
            setup.service(&v2).update(&setup.project.path, &Force::Nothing),
            Err(SkillError::Bundle(path)) if path == "guides/b.md"
        ));
        assert_eq!(
            setup
                .project
                .read(".agents/skills/gputw/SKILL.md")
                .as_deref(),
            Some("skill v1")
        );
        assert_eq!(setup.marker(CopyKind::Agents).version, "1.3.0");
    }

    #[test]
    fn pinned_projects_are_skipped_by_bulk_updates_only() {
        let setup = Setup::new();
        let other = TestProject::create();
        let v1 = TestBundle::create("1.3.0", &V1);
        let v2 = TestBundle::create("1.4.0", &V2);
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        setup
            .service(&v1)
            .install(&other.path, &[Agent::Codex])
            .unwrap();
        let pinned = setup
            .service(&v2)
            .set_pinned(&setup.project.path, true)
            .unwrap();
        let status = setup.service(&v2).status(&setup.project.path).unwrap();
        assert_eq!(status.state(), SkillState::Pinned);

        let bulk = setup.service(&v2).update_all(&Force::Nothing);
        assert_eq!(bulk.skipped, std::slice::from_ref(&pinned));
        assert_eq!(bulk.updated.len(), 1);
        assert!(bulk.failed.is_empty());
        assert_eq!(setup.marker(CopyKind::Agents).version, "1.3.0");

        setup
            .service(&v2)
            .update(&setup.project.path, &Force::Nothing)
            .unwrap();
        assert_eq!(setup.marker(CopyKind::Agents).version, "1.4.0");
        assert!(ProjectList::load(&setup.data.dir).is_pinned(&pinned));
    }

    #[test]
    fn listed_projects_without_a_marker_are_dropped_quietly() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        fs::remove_file(setup.project.file(&CopyKind::Agents.marker_path())).unwrap();
        assert!(setup.service(&v1).projects().is_empty());
        assert!(ProjectList::load(&setup.data.dir).entries.is_empty());
        assert!(matches!(
            setup.service(&v1).status(&setup.project.path),
            Err(SkillError::NotInstalled(_))
        ));
        assert!(matches!(
            setup.service(&v1).set_pinned(&setup.project.path, true),
            Err(SkillError::NotInstalled(_))
        ));
    }

    #[test]
    fn diffs_compare_local_changes_with_the_package() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        setup
            .project
            .write(".agents/skills/gputw/SKILL.md", "my notes\n");
        let (_, diffs) = setup.service(&v1).diff(&setup.project.path, None).unwrap();
        assert_eq!(diffs.len(), 1);
        assert_eq!(diffs[0].path, ".agents/skills/gputw/SKILL.md");
        assert!(diffs[0].diff.contains("-my notes\n+skill v1\n"));
        let (_, named) = setup
            .service(&v1)
            .diff(&setup.project.path, Some(".agents/skills/gputw/LICENSE"))
            .unwrap();
        assert_eq!(named[0].diff, "");
        assert!(matches!(
            setup
                .service(&v1)
                .diff(&setup.project.path, Some("LICENSE")),
            Err(SkillError::UnknownFile(_))
        ));
    }

    #[test]
    fn line_endings_do_not_count_as_local_changes() {
        let setup = Setup::new();
        let v1 = TestBundle::create(
            "1.3.0",
            &[("SKILL.md", "skill\nv1\n"), ("LICENSE", "license\n")],
        );
        let v2 = TestBundle::create(
            "1.4.0",
            &[("SKILL.md", "skill\nv2\n"), ("LICENSE", "license\n")],
        );
        setup
            .service(&v1)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        // What a teammate gets from git with core.autocrlf=true.
        setup
            .project
            .write(".agents/skills/gputw/SKILL.md", "skill\r\nv1\r\n");
        let status = setup.service(&v1).status(&setup.project.path).unwrap();
        assert_eq!(status.state(), SkillState::Latest);
        assert!(status.copies[0].changed.is_empty());
        let report = setup
            .service(&v2)
            .update(&setup.project.path, &Force::Nothing)
            .unwrap();
        assert_eq!(
            report.copies[0].files(&[Action::Update]),
            [".agents/skills/gputw/SKILL.md"]
        );
        assert!(report.kept().is_empty());
        assert_eq!(
            setup
                .project
                .read(".agents/skills/gputw/SKILL.md")
                .as_deref(),
            Some("skill\nv2\n")
        );
    }

    #[test]
    fn older_packages_never_downgrade_newer_copies() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let v2 = TestBundle::create("1.4.0", &V2);
        setup
            .service(&v2)
            .install(&setup.project.path, &[Agent::Codex])
            .unwrap();
        let status = setup.service(&v1).status(&setup.project.path).unwrap();
        assert_eq!(status.state(), SkillState::Latest);
        assert!(!status.copies[0].update_available);
        assert!(status.copies[0].newer_than_package);
        assert!(matches!(
            setup.service(&v1).update(&setup.project.path, &Force::Nothing),
            Err(SkillError::Newer(_))
        ));
        let bulk = setup.service(&v1).update_all(&Force::Nothing);
        assert!(bulk.updated.is_empty());
        assert!(matches!(bulk.failed.as_slice(), [(_, SkillError::Newer(_))]));
        assert_eq!(setup.marker(CopyKind::Agents).version, "1.4.0");
        assert_eq!(
            setup
                .project
                .read(".agents/skills/gputw/SKILL.md")
                .as_deref(),
            Some("skill v2")
        );
        setup
            .service(&v1)
            .update(&setup.project.path, &Force::All)
            .unwrap();
        assert_eq!(setup.marker(CopyKind::Agents).version, "1.3.0");
    }

    #[test]
    fn interrupted_installs_record_what_was_written() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let service = setup.service(&v1);
        // A file where the commands folder belongs: the last write of the Claude copy fails.
        setup.project.write(".claude/commands", "not a folder");
        assert!(matches!(
            service.install(&setup.project.path, &[Agent::Claude]),
            Err(SkillError::Io(_))
        ));
        let marker = setup.marker(CopyKind::Claude);
        assert!(marker.files.contains_key(".claude/skills/gputw/SKILL.md"));
        assert!(!marker.files.contains_key(".claude/commands/gputw-debug.md"));
        assert_eq!(service.projects().len(), 1);

        fs::remove_file(setup.project.file(".claude/commands")).unwrap();
        let report = service
            .update(&setup.project.path, &Force::Nothing)
            .unwrap();
        assert_eq!(
            report.copies[0].files(&[Action::Install]),
            [".claude/commands/gputw-debug.md"]
        );
        assert_eq!(
            setup
                .project
                .read(".claude/commands/gputw-debug.md")
                .as_deref(),
            Some("debug v1")
        );
    }

    #[test]
    fn missing_folders_are_reported() {
        let setup = Setup::new();
        let v1 = TestBundle::create("1.3.0", &V1);
        let missing = setup.project.path.join("missing");
        assert!(matches!(
            setup.service(&v1).install(&missing, &Agent::ALL),
            Err(SkillError::Missing(_))
        ));
    }
}
```

在 `tray/src/skill/mod.rs` 加入 `pub mod engine;`（依字母順序）。

- [ ] **Step 3: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml -- skill::engine`
Expected: 13 個測試全部 FAIL（空殼回傳 `not implemented`）。

- [ ] **Step 4: 實作**

把 `tray/src/skill/engine.rs` 從 `impl SkillService<'_> {` 開始、到 `#[cfg(test)]` 之前的內容整段換成：

```rust
impl SkillService<'_> {
    /// Installs the copies `agents` need. A copy that already has a marker only gains the
    /// agent names; a copy folder without a marker stops the whole install before any write.
    pub fn install(&self, project: &Path, agents: &[Agent]) -> Result<ProjectReport, SkillError> {
        let root = open(project)?;
        let mut existing = Vec::new();
        for kind in copies_for(agents) {
            let marker = find_marker(&root, kind)?;
            if marker.is_none() && root.is_dir(kind.dir()).map_err(SkillError::Io)? {
                return Err(SkillError::Unmanaged(native(root.path(), kind.dir())));
            }
            existing.push((kind, marker));
        }
        let mut prepared = Vec::new();
        for (kind, marker) in existing {
            prepared.push(match marker {
                Some(marker) => Prepared {
                    kind,
                    marker: Some(marker),
                    steps: Vec::new(),
                    contents: BTreeMap::new(),
                },
                None => self.prepare(&root, kind, None, &Force::Nothing)?,
            });
        }
        let mut copies = Vec::new();
        for prepared in prepared {
            let kind = prepared.kind;
            let wanted = agents.iter().copied().filter(|agent| agent.copy() == kind);
            let (marker, result) = match &prepared.marker {
                Some(marker) => {
                    let mut marker = marker.clone();
                    marker.agents.extend(wanted);
                    marker.agents.sort();
                    marker.agents.dedup();
                    (marker, CopyResult::AlreadyInstalled)
                }
                None => {
                    let written = commit(&root, &prepared);
                    let done = written
                        .as_ref()
                        .err()
                        .map_or(prepared.steps.len(), |stopped| stopped.done);
                    let marker = Marker {
                        version: self.bundle.version.clone(),
                        commit: self.bundle.commit.clone(),
                        agents: wanted.collect(),
                        files: partial(&BTreeMap::new(), &prepared.steps, done),
                    };
                    if let Err(stopped) = written {
                        // Record what was written, so `skill update` can finish the copy.
                        write_marker(&root, kind, &marker)?;
                        let _ = self.remember(root.path());
                        return Err(stopped.error);
                    }
                    (marker, CopyResult::Installed)
                }
            };
            if prepared.marker.as_ref() != Some(&marker) {
                write_marker(&root, kind, &marker)?;
            }
            copies.push(CopyReport {
                kind,
                agents: marker.agents,
                result,
                steps: prepared.steps,
            });
        }
        self.remember(root.path())?;
        Ok(ProjectReport {
            path: root.path().to_path_buf(),
            version: self.bundle.version.clone(),
            copies,
        })
    }

    /// Updates every copy in `project`, pinned or not. A marker gets the new version only after
    /// every file of that copy was written; an interrupted copy keeps its old version and
    /// records only the finished steps. Refuses to downgrade a newer copy unless `Force::All`.
    pub fn update(&self, project: &Path, force: &Force) -> Result<ProjectReport, SkillError> {
        let root = open(project)?;
        let mut prepared = Vec::new();
        for kind in CopyKind::ALL {
            if let Some(marker) = find_marker(&root, kind)? {
                if *force != Force::All && newer(&marker.version, &self.bundle.version) {
                    return Err(SkillError::Newer(root.path().to_path_buf()));
                }
                prepared.push(self.prepare(&root, kind, Some(marker), force)?);
            }
        }
        if prepared.is_empty() {
            return Err(SkillError::NotInstalled(root.path().to_path_buf()));
        }
        if let Force::Files(names) = force {
            for name in names {
                // A user's own file at a new destination is never managed, so never forced.
                let known = prepared.iter().any(|copy| {
                    copy.steps
                        .iter()
                        .any(|step| step.dest == *name && step.action != Action::KeepUnmanaged)
                });
                if !known {
                    return Err(SkillError::UnknownFile(name.clone()));
                }
            }
        }
        let mut copies = Vec::new();
        for prepared in prepared {
            if let Err(stopped) = commit(&root, &prepared) {
                // Keep the old version so the copy still shows as updatable; finished steps
                // record their new hash, the rest keep the old one.
                if let Some(old) = &prepared.marker {
                    let marker = Marker {
                        files: partial(&old.files, &prepared.steps, stopped.done),
                        ..old.clone()
                    };
                    write_marker(&root, prepared.kind, &marker)?;
                }
                return Err(stopped.error);
            }
            let agents = prepared
                .marker
                .as_ref()
                .map(|marker| marker.agents.clone())
                .unwrap_or_default();
            let marker = Marker {
                version: self.bundle.version.clone(),
                commit: self.bundle.commit.clone(),
                agents: agents.clone(),
                files: plan::recorded(&prepared.steps),
            };
            write_marker(&root, prepared.kind, &marker)?;
            copies.push(CopyReport {
                kind: prepared.kind,
                agents,
                result: CopyResult::Updated,
                steps: prepared.steps,
            });
        }
        self.remember(root.path())?;
        Ok(ProjectReport {
            path: root.path().to_path_buf(),
            version: self.bundle.version.clone(),
            copies,
        })
    }

    /// `skill update --all`: every listed project except pinned ones.
    pub fn update_all(&self, force: &Force) -> BulkUpdate {
        let mut outcome = BulkUpdate {
            updated: Vec::new(),
            failed: Vec::new(),
            skipped: Vec::new(),
        };
        for entry in self.projects() {
            if entry.pinned {
                outcome.skipped.push(entry.path);
                continue;
            }
            match self.update(&entry.path, force) {
                Ok(report) => outcome.updated.push(report),
                Err(error) => outcome.failed.push((entry.path, error)),
            }
        }
        outcome
    }

    pub fn status(&self, project: &Path) -> Result<ProjectStatus, SkillError> {
        let root = open(project)?;
        let mut copies = Vec::new();
        for kind in CopyKind::ALL {
            let Some(marker) = find_marker(&root, kind)? else {
                continue;
            };
            let local = local_hashes(&root, marker.files.keys().map(String::as_str))?;
            let (changed, deleted) = plan::local_changes(&marker.files, &local);
            copies.push(CopyStatus {
                kind,
                agents: marker.agents,
                update_available: newer(&self.bundle.version, &marker.version),
                newer_than_package: newer(&marker.version, &self.bundle.version),
                version: marker.version,
                commit: marker.commit,
                changed,
                deleted,
            });
        }
        if copies.is_empty() {
            return Err(SkillError::NotInstalled(root.path().to_path_buf()));
        }
        Ok(ProjectStatus {
            pinned: ProjectList::load(self.dir).is_pinned(root.path()),
            path: root.path().to_path_buf(),
            copies,
        })
    }

    pub fn statuses(&self) -> Vec<(PathBuf, Result<ProjectStatus, SkillError>)> {
        self.projects()
            .into_iter()
            .map(|entry| {
                let status = self.status(&entry.path);
                (entry.path, status)
            })
            .collect()
    }

    /// The project list, without folders that are gone or no longer hold a marker file.
    pub fn projects(&self) -> Vec<ProjectEntry> {
        let mut list = ProjectList::load(self.dir);
        let before = list.entries.len();
        list.entries.retain(|entry| has_copy(&entry.path));
        if list.entries.len() != before {
            let _ = list.save(self.dir);
        }
        list.entries
    }

    pub fn set_pinned(&self, project: &Path, pinned: bool) -> Result<PathBuf, SkillError> {
        let root = open(project)?;
        if !has_copy(root.path()) {
            return Err(SkillError::NotInstalled(root.path().to_path_buf()));
        }
        let mut list = ProjectList::load(self.dir);
        list.set_pinned(root.path(), pinned);
        list.save(self.dir).map_err(SkillError::Io)?;
        Ok(root.path().to_path_buf())
    }

    /// Local changes compared with the packaged version. `file` also shows an unchanged file.
    pub fn diff(
        &self,
        project: &Path,
        file: Option<&str>,
    ) -> Result<(PathBuf, Vec<FileDiff>), SkillError> {
        let root = open(project)?;
        let mut diffs = Vec::new();
        let mut installed = false;
        let mut matched = false;
        for kind in CopyKind::ALL {
            let Some(marker) = find_marker(&root, kind)? else {
                continue;
            };
            installed = true;
            let sources: BTreeMap<String, String> = kind
                .entries(&self.bundle.files)
                .into_iter()
                .map(|entry| (entry.dest, entry.source))
                .collect();
            for (dest, before) in &marker.files {
                if file.is_some_and(|name| name != dest) {
                    continue;
                }
                matched = true;
                let Some(local) = root.read(dest).map_err(SkillError::Io)? else {
                    continue;
                };
                if file.is_none() && content_hash(&local) == *before {
                    continue;
                }
                let packaged = match sources.get(dest) {
                    Some(source) => self
                        .bundle
                        .read(source)
                        .map_err(|_| SkillError::Bundle(source.clone()))?,
                    None => Vec::new(),
                };
                let new_label = format!("{dest} (Skill {})", self.bundle.version);
                diffs.push(FileDiff {
                    path: dest.clone(),
                    diff: diff::unified(dest, &new_label, &local, &packaged),
                });
            }
        }
        if !installed {
            return Err(SkillError::NotInstalled(root.path().to_path_buf()));
        }
        if let (Some(name), false) = (file, matched) {
            return Err(SkillError::UnknownFile(name.to_owned()));
        }
        Ok((root.path().to_path_buf(), diffs))
    }

    fn prepare(
        &self,
        root: &ProjectRoot,
        kind: CopyKind,
        marker: Option<Marker>,
        force: &Force,
    ) -> Result<Prepared, SkillError> {
        let installed = marker
            .as_ref()
            .map(|marker| marker.files.clone())
            .unwrap_or_default();
        // Every packaged file is read and checked against its pin here, before any write. The
        // plan compares line-ending-neutral content hashes, the same kind the marker records.
        let mut entries = kind.entries(&self.bundle.files);
        let mut packaged = BTreeMap::new();
        for entry in &mut entries {
            let bytes = self
                .bundle
                .read(&entry.source)
                .map_err(|_| SkillError::Bundle(entry.source.clone()))?;
            entry.sha256 = content_hash(&bytes);
            packaged.insert(entry.dest.clone(), bytes);
        }
        let dests = installed
            .keys()
            .map(String::as_str)
            .chain(entries.iter().map(|entry| entry.dest.as_str()));
        let local = local_hashes(root, dests)?;
        let steps = plan::plan(&installed, &entries, &local, force);
        let contents = steps
            .iter()
            .filter(|step| step.action.writes())
            .filter_map(|step| Some((step.dest.clone(), packaged.remove(&step.dest)?)))
            .collect();
        Ok(Prepared {
            kind,
            marker,
            steps,
            contents,
        })
    }

    fn remember(&self, path: &Path) -> Result<(), SkillError> {
        let mut list = ProjectList::load(self.dir);
        if list.find(path).is_some() {
            return Ok(());
        }
        list.add(path);
        list.save(self.dir).map_err(SkillError::Io)
    }
}

fn open(project: &Path) -> Result<ProjectRoot, SkillError> {
    ProjectRoot::open(project).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            SkillError::Missing(project.to_path_buf())
        } else {
            SkillError::Io(error)
        }
    })
}

/// Runs the steps in order. On failure, reports how many steps had finished.
fn commit(root: &ProjectRoot, prepared: &Prepared) -> Result<(), Interrupted> {
    for (done, step) in prepared.steps.iter().enumerate() {
        let result = if let Some(bytes) = prepared.contents.get(&step.dest) {
            root.write(&step.dest, bytes)
        } else if step.action.deletes() {
            root.remove(&step.dest)
        } else {
            Ok(())
        };
        if let Err(error) = result {
            return Err(Interrupted {
                done,
                error: SkillError::Io(error),
            });
        }
    }
    Ok(())
}

/// The marker's file list after only the first `done` steps ran: finished steps record their
/// new hash, the rest keep what `installed` recorded.
fn partial(
    installed: &BTreeMap<String, String>,
    steps: &[Step],
    done: usize,
) -> BTreeMap<String, String> {
    let mut files = plan::recorded(&steps[..done]);
    for step in &steps[done..] {
        if let Some(before) = installed.get(&step.dest) {
            files.insert(step.dest.clone(), before.clone());
        }
    }
    files
}

/// True when version `first` is newer than `second`. Unparsable versions compare as not newer.
fn newer(first: &str, second: &str) -> bool {
    matches!(
        (version_parts(first), version_parts(second)),
        (Some(first), Some(second)) if first > second
    )
}

fn find_marker(root: &ProjectRoot, kind: CopyKind) -> Result<Option<Marker>, SkillError> {
    let path = kind.marker_path();
    let Some(bytes) = root.read(&path).map_err(SkillError::Io)? else {
        return Ok(None);
    };
    serde_json::from_slice(&bytes)
        .ok()
        .and_then(|value| Marker::from_json(kind, &value))
        .map(Some)
        .ok_or_else(|| SkillError::Marker(native(root.path(), &path)))
}

fn write_marker(root: &ProjectRoot, kind: CopyKind, marker: &Marker) -> Result<(), SkillError> {
    let mut text = serde_json::to_string_pretty(&marker.to_json())
        .map_err(|error| SkillError::Io(io::Error::other(error)))?;
    text.push('\n');
    root.write(&kind.marker_path(), text.as_bytes())
        .map_err(SkillError::Io)
}

fn local_hashes<'a>(
    root: &ProjectRoot,
    dests: impl Iterator<Item = &'a str>,
) -> Result<BTreeMap<String, String>, SkillError> {
    let mut local = BTreeMap::new();
    for dest in dests {
        if let Some(hash) = root.hash(dest).map_err(SkillError::Io)? {
            local.insert(dest.to_owned(), hash);
        }
    }
    Ok(local)
}

fn has_copy(path: &Path) -> bool {
    CopyKind::ALL
        .iter()
        .any(|kind| native(path, &kind.marker_path()).is_file())
}

fn native(root: &Path, relative: &str) -> PathBuf {
    root.join(relative.replace('/', "\\"))
}
```

- [ ] **Step 5: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml -- skill`
Expected: `skill::` 底下全部測試 PASS（`engine` 13 個，加上 Task 2-5 的 28 個，共 41 個）。

- [ ] **Step 6: 檢查並 commit**

Run：三個 Global Constraints 檢查指令（先 fmt）。

```powershell
git add tray/src/text.rs tray/src/skill/mod.rs tray/src/skill/engine.rs
git commit -m "Install, update and pin Skill copies in project folders" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 7: `gputw-mcp-cli skill …`

**Files:**
- Modify: `tray/src/text.rs`, `tray/src/cli/mod.rs`, `tray/src/cli/testing.rs`
- Create: `tray/src/cli/skill.rs`

**Interfaces:**
- Consumes: Task 6 的 `SkillService` 與型別；Task 2 的 `Bundle::beside_exe`、`labels`、`parse_agents`；第 1 期的 `cli::{Context, Report, Failure, Exit, Parsed, parse}`、`cli::keys::extra_argument`（`pub(super)`，`cli` 底下的模組都能用）、`cli::testing::Harness`（`create()`、`run(&mut self, &[&str]) -> Outcome`，`Outcome { exit, json, stderr }`）。
- Produces:
  - `cli::Context` 新欄位 `pub skill_bundle: &'a dyn Fn() -> io::Result<Bundle>`；`gputw-mcp-cli.exe` 用 `Bundle::beside_exe`。`cli::testing::Harness` 新欄位 `pub skill: Option<Bundle>`（`None` 時回傳 `NotFound`）。
  - `gputw_mcp::cli::skill::run(args: &[String], cx: &mut Context) -> Result<Report, Failure>`、`cli::skill::normalize_file(text: &str) -> String`（`\` → `/`、去掉開頭的 `./`）。
  - 指令與 `--json` 輸出（另有 `"schemaVersion": 1`）：
    - `skill install <專案> [--agent claude,codex,gemini]` → `{"project", "version", "copies": [{"dir", "agents", "result", "installed", "updated", "removed", "kept", "deleted"}]}`。
    - `skill update <專案>|--all [--force <檔案>…|--force-all]` → `{"projects": [<同上>| {"project", "error": {"code", "message"}}], "skipped": [路徑]}`；`--all` 有任何專案失敗時結束碼 1。`--force <檔案>` 不能與 `--all` 或 `--force-all` 同時使用（結束碼 2）。
    - `skill status [<專案>]` → `{"bundle": {"version", "commit"}, "projects": [{"project", "pinned", "state", "copies": [{"dir", "agents", "version", "commit", "updateAvailable", "newerThanPackage", "localChanges", "deleted"}]}]}`。
    - `skill diff <專案> [<檔案>]` → `{"project", "files": [{"path", "diff"}]}`。
    - `skill pin <專案>`／`skill unpin <專案>` → `{"project", "pinned"}`。
    - `skill list` → `{"projects": [{"project", "pinned"}]}`。
    - 錯誤碼：資料夾不存在或沒有 Skill 副本 → `not-found`（結束碼 3）；資料夾已存在但沒有標記檔 → `unmanaged`（1）；標記檔無法讀取 → `marker`（1）；專案的 Skill 副本來自較新的套件、沒有 `--force-all` → `newer`（1）；套件內 Skill 遺失或被改 → `bundle`（1）；`--force` 指定的檔案不受管 → `usage`（2）；其他 → `io`（1）。
  - 新字串：`skill_bundle_unavailable` 與 `cli_skill_*`、`cli_bad_agents`、`cli_missing_project`、`cli_update_target`、`cli_force_conflict`、`cli_force_with_all`；`cli_usage` 加入 `skill` 指令。

- [ ] **Step 1: 字串**

在 `tray/src/text.rs` 的 `texts!` 最後加入：

```rust
    skill_bundle_unavailable: "無法讀取套件內的 Skill：{error}。請確認 skill 資料夾和 gputw-mcp.exe 在同一個資料夾。", "Could not read the packaged Skill: {error}. Make sure the skill folder is next to gputw-mcp.exe.";
    cli_skill_installed: "已把 Skill {version} 安裝到 {dir}（{agents}）。", "Installed Skill {version} in {dir} ({agents}).";
    cli_skill_already: "{dir} 已有 Skill 副本，檔案沒有變更（{agents}）。要更新請執行 gputw-mcp-cli skill update。", "{dir} already has a Skill copy; no files changed ({agents}). Run gputw-mcp-cli skill update to update it.";
    cli_skill_updated: "已把 {path} 更新到 Skill {version}。", "Updated {path} to Skill {version}.";
    cli_skill_kept: "以下檔案有本地修改，已保留（加上 --force <檔案> 或 --force-all 才會覆蓋）：", "These files have local changes and were kept (add --force <file> or --force-all to overwrite them):";
    cli_skill_deleted: "以下檔案已在本機刪除，沒有放回（加上 --force <檔案> 可以放回）：", "These files were deleted locally and were not restored (add --force <file> to restore them):";
    cli_skill_skipped: "略過已釘選的專案：{path}", "Skipped pinned project: {path}";
    cli_skill_failed: "無法更新 {path}：{error}", "Could not update {path}: {error}";
    cli_skill_updated_all: "已更新 {count} 個專案。", "Updated {count} projects.";
    cli_skill_no_projects: "還沒有安裝 Skill 的專案。執行 gputw-mcp-cli skill install <專案資料夾> 安裝。", "No project has the Skill yet. Run gputw-mcp-cli skill install <project-folder> to install it.";
    cli_skill_list_header: "專案資料夾 | 釘選", "Project folder | Pinned";
    cli_skill_status_header: "專案資料夾 | AI 工具 | 版本 | 狀態", "Project folder | AI tools | Version | Status";
    cli_skill_changed_line: "  本地修改：{path}", "  Local change: {path}";
    cli_skill_deleted_line: "  已刪除：{path}", "  Deleted: {path}";
    cli_skill_bundle: "套件內的 Skill：{version}（{commit}）", "Packaged Skill: {version} ({commit})";
    cli_skill_no_changes: "沒有本地修改。", "No local changes.";
    cli_skill_pinned: "已釘選 {path}。skill update --all 會略過它。", "Pinned {path}. skill update --all skips it.";
    cli_skill_unpinned: "已解除釘選 {path}。", "Unpinned {path}.";
    cli_bad_agents: "--agent 只接受 claude、codex、gemini，以逗號分隔。", "--agent accepts claude, codex and gemini, separated by commas.";
    cli_missing_project: "請指定專案資料夾。", "Specify a project folder.";
    cli_update_target: "請指定專案資料夾，或使用 --all。", "Specify a project folder or --all.";
    cli_force_conflict: "--force 與 --force-all 不能同時使用。", "Use either --force or --force-all, not both.";
    cli_force_with_all: "--all 只能搭配 --force-all。", "--all can only be combined with --force-all.";
```

再把 `cli_usage:` 那一整行換成：

```rust
    cli_usage: "用法：gputw-mcp-cli [--json] <指令>\n\n  key list [--check]\n  key add <名稱> [--expires <yyyy-mm-dd>|never] [--default] [--stdin] [--no-check]\n  key rotate <名稱> [--expires <yyyy-mm-dd>|never] [--default] [--stdin] [--no-check]\n  key rename <舊名稱> <新名稱>\n  key remove <名稱> [--yes]\n  key default [<名稱>|--clear]\n  key check [<名稱>|--all]\n  key expires <名稱> <yyyy-mm-dd>|never\n  key command [<名稱>] [--client codex|json]\n  key resolve [--key <名稱>]\n  key import-env [--name <名稱>] [--remove-env] [--no-check]\n  skill install <專案資料夾> [--agent claude,codex,gemini]\n  skill update <專案資料夾>|--all [--force <檔案>]… [--force-all]\n  skill status [<專案資料夾>]\n  skill diff <專案資料夾> [<檔案>]\n  skill pin <專案資料夾>\n  skill unpin <專案資料夾>\n  skill list\n  connections\n  --version", "Usage: gputw-mcp-cli [--json] <command>\n\n  key list [--check]\n  key add <name> [--expires <yyyy-mm-dd>|never] [--default] [--stdin] [--no-check]\n  key rotate <name> [--expires <yyyy-mm-dd>|never] [--default] [--stdin] [--no-check]\n  key rename <old-name> <new-name>\n  key remove <name> [--yes]\n  key default [<name>|--clear]\n  key check [<name>|--all]\n  key expires <name> <yyyy-mm-dd>|never\n  key command [<name>] [--client codex|json]\n  key resolve [--key <name>]\n  key import-env [--name <name>] [--remove-env] [--no-check]\n  skill install <project-folder> [--agent claude,codex,gemini]\n  skill update <project-folder>|--all [--force <file>]… [--force-all]\n  skill status [<project-folder>]\n  skill diff <project-folder> [<file>]\n  skill pin <project-folder>\n  skill unpin <project-folder>\n  skill list\n  connections\n  --version";
```

- [ ] **Step 2: CLI 架構接上 `skill`**

在 `tray/src/cli/mod.rs`：

1. 在 `pub mod keys;` 下一行加入 `pub mod skill;`。
2. import 區加入 `use crate::skill::bundle::Bundle;`。
3. `pub struct Context<'a>` 的最後一個欄位 `pub in_temp: bool,` 之後加入：

```rust
    /// The packaged Skill. Tests supply a temporary bundle.
    pub skill_bundle: &'a dyn Fn() -> io::Result<Bundle>,
```

4. `fn dispatch` 在 `connections` 那一個分支之後加入：

```rust
        Some((command, rest)) if command == "skill" => skill::run(rest, cx),
```

5. `pub fn main` 建立 `Context` 時，在 `in_temp: mcp_config::in_temporary_folder(&launcher),` 之前加入：

```rust
        skill_bundle: &Bundle::beside_exe,
```

在 `tray/src/cli/testing.rs`：

1. import 區加入 `use crate::skill::bundle::Bundle;`。
2. `pub struct Harness` 的 `pub in_temp: bool,` 之後加入 `pub skill: Option<Bundle>,`。
3. `Harness::create` 的 `in_temp: false,` 之後加入 `skill: None,`。
4. `Harness::run` 在 `let mut cx = Context {` 之前加入：

```rust
        let bundle = self.skill.clone();
        let skill_bundle = move || {
            bundle
                .clone()
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no test bundle"))
        };
```

並在 `Context` 初始化的 `in_temp: self.in_temp,` 之後加入 `skill_bundle: &skill_bundle,`。

- [ ] **Step 3: 寫測試與空殼**

建立 `tray/src/cli/skill.rs`：

```rust
//! `skill …`: install and update the GPUtw Skill in project folders.

use super::{Context, Failure, Report};
use crate::text::t;

pub fn run(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let _ = (args, cx);
    Err(Failure::usage(t().cli_usage))
}

pub fn normalize_file(text: &str) -> String {
    text.to_owned()
}

#[cfg(test)]
mod tests {
    use super::normalize_file;
    use crate::cli::testing::Harness;
    use crate::cli::Exit;
    use crate::skill::testing::{TestBundle, TestProject};

    const V1: [(&str, &str); 3] = [
        ("SKILL.md", "skill v1\n"),
        ("LICENSE", "license\n"),
        ("commands/gputw-debug.md", "debug v1\n"),
    ];

    fn harness(bundle: &TestBundle) -> Harness {
        let mut harness = Harness::create();
        harness.skill = Some(bundle.bundle.clone());
        harness
    }

    fn path(project: &TestProject) -> String {
        project.path.display().to_string()
    }

    #[test]
    fn install_status_diff_and_update_report_local_changes() {
        let bundle = TestBundle::create("1.3.0", &V1);
        let mut harness = harness(&bundle);
        let project = TestProject::create();
        let installed = harness.run(&["skill", "install", &path(&project), "--agent", "codex"]);
        assert_eq!(installed.exit, Exit::Success, "{}", installed.stderr);
        assert_eq!(installed.json["copies"][0]["dir"], ".agents/skills/gputw");
        assert_eq!(installed.json["copies"][0]["result"], "installed");
        assert_eq!(project.read(".claude/skills/gputw/SKILL.md"), None);

        project.write(".agents/skills/gputw/SKILL.md", "mine\n");
        let status = harness.run(&["skill", "status", &path(&project)]);
        assert_eq!(status.json["projects"][0]["state"], "local-changes");
        assert_eq!(
            status.json["projects"][0]["copies"][0]["localChanges"][0],
            ".agents/skills/gputw/SKILL.md"
        );
        let diff = harness.run(&["skill", "diff", &path(&project)]);
        assert!(diff.json["files"][0]["diff"]
            .as_str()
            .unwrap()
            .contains("-mine\n+skill v1\n"));

        let kept = harness.run(&["skill", "update", &path(&project)]);
        assert_eq!(kept.exit, Exit::Success);
        assert_eq!(
            kept.json["projects"][0]["copies"][0]["kept"][0],
            ".agents/skills/gputw/SKILL.md"
        );
        assert!(kept.stderr.contains(".agents/skills/gputw/SKILL.md"));
        let forced = harness.run(&[
            "skill",
            "update",
            &path(&project),
            "--force",
            r".agents\skills\gputw\SKILL.md",
        ]);
        assert_eq!(forced.exit, Exit::Success, "{}", forced.stderr);
        assert_eq!(
            project.read(".agents/skills/gputw/SKILL.md").as_deref(),
            Some("skill v1\n")
        );
    }

    #[test]
    fn pins_and_the_project_list() {
        let bundle = TestBundle::create("1.3.0", &V1);
        let mut harness = harness(&bundle);
        let project = TestProject::create();
        harness.run(&["skill", "install", &path(&project)]);
        let pinned = harness.run(&["skill", "pin", &path(&project)]);
        assert_eq!(pinned.json["pinned"], true);
        let listed = harness.run(&["skill", "list"]);
        assert_eq!(listed.json["projects"][0]["pinned"], true);
        let all = harness.run(&["skill", "update", "--all"]);
        assert_eq!(all.exit, Exit::Success);
        assert_eq!(
            all.json["skipped"][0],
            listed.json["projects"][0]["project"]
        );
        assert_eq!(
            harness.run(&["skill", "unpin", &path(&project)]).json["pinned"],
            false
        );
    }

    #[test]
    fn errors_map_to_exit_codes() {
        let bundle = TestBundle::create("1.3.0", &V1);
        let mut harness = harness(&bundle);
        let project = TestProject::create();
        let missing = project.path.join("missing").display().to_string();
        assert_eq!(
            harness.run(&["skill", "install", &missing]).exit,
            Exit::NotFound
        );
        assert_eq!(
            harness.run(&["skill", "status", &path(&project)]).exit,
            Exit::NotFound
        );
        project.write(".claude/skills/gputw/SKILL.md", "clone");
        let unmanaged = harness.run(&["skill", "install", &path(&project), "--agent", "claude"]);
        assert_eq!(unmanaged.exit, Exit::Error);
        assert_eq!(unmanaged.json["error"]["code"], "unmanaged");
        assert_eq!(
            harness
                .run(&["skill", "install", &path(&project), "--agent", "cursor"])
                .exit,
            Exit::Usage
        );
        assert_eq!(harness.run(&["skill", "update"]).exit, Exit::Usage);
        assert_eq!(
            harness
                .run(&["skill", "update", "--all", "--force", "x", "--force-all"])
                .exit,
            Exit::Usage
        );
        assert_eq!(
            harness
                .run(&["skill", "update", "--all", "--force", "x"])
                .exit,
            Exit::Usage
        );
        harness.skill = None;
        let no_bundle = harness.run(&["skill", "list"]);
        assert_eq!(no_bundle.exit, Exit::Error);
        assert_eq!(no_bundle.json["error"]["code"], "bundle");
    }

    #[test]
    fn force_paths_accept_windows_separators() {
        assert_eq!(
            normalize_file(r".\.claude\commands\gputw-debug.md"),
            ".claude/commands/gputw-debug.md"
        );
        assert_eq!(
            normalize_file(".agents/skills/gputw/SKILL.md"),
            ".agents/skills/gputw/SKILL.md"
        );
    }
}
```

- [ ] **Step 4: 跑測試確認失敗**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml -- cli::skill`
Expected: 4 個測試 FAIL。

- [ ] **Step 5: 實作**

把 `tray/src/cli/skill.rs` 在 `#[cfg(test)]` 之前的內容整段換成：

```rust
//! `skill …`: install and update the GPUtw Skill in project folders.

use super::keys::extra_argument;
use super::{parse, Context, Exit, Failure, Parsed, Report};
use crate::skill::bundle::Bundle;
use crate::skill::engine::{
    CopyReport, CopyResult, ProjectReport, ProjectStatus, SkillError, SkillService,
};
use crate::skill::layout::{labels, parse_agents, Agent};
use crate::skill::plan::{Action, Force};
use crate::text::{fill, t};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{self, Path, PathBuf};

pub fn run(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let Some((command, rest)) = args.split_first() else {
        return Err(Failure::usage(t().cli_usage));
    };
    match command.as_str() {
        "install" => install(rest, cx),
        "update" => update(rest, cx),
        "status" => status(rest, cx),
        "diff" => diff(rest, cx),
        "pin" => pin(rest, cx, true),
        "unpin" => pin(rest, cx, false),
        "list" => list(rest, cx),
        _ => Err(Failure::usage(t().cli_usage)),
    }
}

/// `--force` paths as `skill status` prints them; backslashes and a leading `.\` are accepted.
pub fn normalize_file(text: &str) -> String {
    let slashes = text.replace('\\', "/");
    slashes.trim_start_matches("./").to_owned()
}

fn bundle(cx: &Context) -> Result<Bundle, Failure> {
    (cx.skill_bundle)().map_err(|error| {
        Failure::error(
            "bundle",
            fill(
                t().skill_bundle_unavailable,
                &[("error", &error.to_string())],
            ),
        )
    })
}

fn failure(error: SkillError) -> Failure {
    let code = failure_code(&error);
    let exit = match code {
        "not-found" => Exit::NotFound,
        "usage" => Exit::Usage,
        _ => Exit::Error,
    };
    Failure {
        exit,
        code,
        message: error.to_string(),
    }
}

fn folder(text: &str) -> Result<PathBuf, Failure> {
    path::absolute(text).map_err(Failure::io)
}

fn one_project(parsed: &Parsed) -> Result<PathBuf, Failure> {
    match parsed.positional.as_slice() {
        [project] => folder(project),
        [] => Err(Failure::usage(t().cli_missing_project)),
        [_, extra, ..] => Err(extra_argument(extra)),
    }
}

fn shown(path: &Path) -> String {
    path.display().to_string()
}

fn agent_ids(agents: &[Agent]) -> Vec<&'static str> {
    agents.iter().map(|agent| agent.as_str()).collect()
}

fn copy_json(copy: &CopyReport) -> Value {
    json!({
        "dir": copy.kind.dir(),
        "agents": agent_ids(&copy.agents),
        "result": copy.result.as_str(),
        "installed": copy.files(&[Action::Install, Action::Adopt]),
        "updated": copy.files(&[Action::Update, Action::Overwrite]),
        "removed": copy.files(&[Action::Remove, Action::ForceRemove]),
        "kept": copy.files(&[Action::KeepChanged, Action::KeepRemoved, Action::KeepUnmanaged]),
        "deleted": copy.files(&[Action::KeepDeleted]),
    })
}

fn project_json(report: &ProjectReport) -> Value {
    let copies: Vec<Value> = report.copies.iter().map(copy_json).collect();
    json!({
        "project": shown(&report.path),
        "version": report.version,
        "copies": copies,
    })
}

fn with_kept(mut result: Report, report: &ProjectReport) -> Report {
    let text = t();
    let kept = report.kept();
    if !kept.is_empty() {
        result = result.warn(format!("{}\n  {}", text.cli_skill_kept, kept.join("\n  ")));
    }
    let deleted = report.deleted();
    if !deleted.is_empty() {
        result = result.warn(format!(
            "{}\n  {}",
            text.cli_skill_deleted,
            deleted.join("\n  ")
        ));
    }
    result
}

fn install(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &["--agent"], &[])?;
    let project = one_project(&parsed)?;
    let agents = match parsed.value("--agent") {
        Some(text) => parse_agents(text).ok_or_else(|| Failure::usage(t().cli_bad_agents))?,
        None => Agent::ALL.to_vec(),
    };
    let bundle = bundle(cx)?;
    let service = SkillService {
        bundle: &bundle,
        dir: cx.dir,
    };
    let report = service.install(&project, &agents).map_err(failure)?;
    let text = t();
    let lines: Vec<String> = report
        .copies
        .iter()
        .map(|copy| {
            let template = if copy.result == CopyResult::AlreadyInstalled {
                text.cli_skill_already
            } else {
                text.cli_skill_installed
            };
            fill(
                template,
                &[
                    ("dir", copy.kind.dir()),
                    ("agents", &labels(&copy.agents)),
                    ("version", &report.version),
                ],
            )
        })
        .collect();
    Ok(with_kept(
        Report::new(project_json(&report), lines.join("\n")),
        &report,
    ))
}

/// Pulls every `--force <file>` pair out before the remaining options are parsed.
fn take_force(args: &[String]) -> Result<(BTreeSet<String>, Vec<String>), Failure> {
    let mut forced = BTreeSet::new();
    let mut rest = Vec::new();
    let mut items = args.iter();
    while let Some(arg) = items.next() {
        if arg == "--force" {
            let value = items.next().ok_or_else(|| {
                Failure::usage(fill(t().cli_missing_value, &[("flag", "--force")]))
            })?;
            forced.insert(normalize_file(value));
        } else {
            rest.push(arg.clone());
        }
    }
    Ok((forced, rest))
}

fn update(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let text = t();
    let (forced, rest) = take_force(args)?;
    let parsed = parse(&rest, &[], &["--all", "--force-all"])?;
    let force = match (parsed.switch("--force-all"), forced.is_empty()) {
        (true, false) => return Err(Failure::usage(text.cli_force_conflict)),
        (true, true) => Force::All,
        (false, true) => Force::Nothing,
        (false, false) => Force::Files(forced),
    };
    let bundle = bundle(cx)?;
    let service = SkillService {
        bundle: &bundle,
        dir: cx.dir,
    };
    if !parsed.switch("--all") {
        let project = match parsed.positional.as_slice() {
            [] => return Err(Failure::usage(text.cli_update_target)),
            _ => one_project(&parsed)?,
        };
        let report = service.update(&project, &force).map_err(failure)?;
        let message = fill(
            text.cli_skill_updated,
            &[("path", &shown(&report.path)), ("version", &report.version)],
        );
        let json = json!({ "projects": [project_json(&report)], "skipped": [] });
        return Ok(with_kept(Report::new(json, message), &report));
    }
    if let Some(extra) = parsed.positional.first() {
        return Err(extra_argument(extra));
    }
    if matches!(force, Force::Files(_)) {
        return Err(Failure::usage(text.cli_force_with_all));
    }
    let outcome = service.update_all(&force);
    let mut projects: Vec<Value> = outcome.updated.iter().map(project_json).collect();
    let mut lines = vec![fill(
        text.cli_skill_updated_all,
        &[("count", &outcome.updated.len().to_string())],
    )];
    for path in &outcome.skipped {
        lines.push(fill(text.cli_skill_skipped, &[("path", &shown(path))]));
    }
    let mut result = Report::new(Value::Null, String::new());
    for (path, error) in &outcome.failed {
        let message = error.to_string();
        lines.push(fill(
            text.cli_skill_failed,
            &[("path", &shown(path)), ("error", &message)],
        ));
        projects.push(json!({
            "project": shown(path),
            "error": { "code": failure_code(error), "message": message },
        }));
        result = result.with_exit(Exit::Error);
    }
    for report in &outcome.updated {
        result = with_kept(result, report);
    }
    let skipped: Vec<String> = outcome.skipped.iter().map(|path| shown(path)).collect();
    result.json = json!({ "projects": projects, "skipped": skipped });
    result.text = lines.join("\n");
    Ok(result)
}

fn failure_code(error: &SkillError) -> &'static str {
    match error {
        SkillError::Missing(_) | SkillError::NotInstalled(_) => "not-found",
        SkillError::Unmanaged(_) => "unmanaged",
        SkillError::Marker(_) => "marker",
        SkillError::Newer(_) => "newer",
        SkillError::Bundle(_) => "bundle",
        SkillError::UnknownFile(_) => "usage",
        SkillError::Io(_) => "io",
    }
}

fn status_json(status: &ProjectStatus) -> Value {
    let copies: Vec<Value> = status
        .copies
        .iter()
        .map(|copy| {
            json!({
                "dir": copy.kind.dir(),
                "agents": agent_ids(&copy.agents),
                "version": copy.version,
                "commit": copy.commit,
                "updateAvailable": copy.update_available,
                "newerThanPackage": copy.newer_than_package,
                "localChanges": copy.changed,
                "deleted": copy.deleted,
            })
        })
        .collect();
    json!({
        "project": shown(&status.path),
        "pinned": status.pinned,
        "state": status.state().as_str(),
        "copies": copies,
    })
}

fn status_lines(status: &ProjectStatus, lines: &mut Vec<String>) {
    let text = t();
    lines.push(format!(
        "{} | {} | {} | {}",
        shown(&status.path),
        labels(&status.agents()),
        status.version_label(text),
        status.state().label(text),
    ));
    for copy in &status.copies {
        for path in &copy.changed {
            lines.push(fill(text.cli_skill_changed_line, &[("path", path)]));
        }
        for path in &copy.deleted {
            lines.push(fill(text.cli_skill_deleted_line, &[("path", path)]));
        }
    }
}

fn status(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let text = t();
    let parsed = parse(args, &[], &[])?;
    let bundle = bundle(cx)?;
    let service = SkillService {
        bundle: &bundle,
        dir: cx.dir,
    };
    let mut lines = vec![
        fill(
            text.cli_skill_bundle,
            &[("version", &bundle.version), ("commit", &bundle.commit)],
        ),
        text.cli_skill_status_header.to_owned(),
    ];
    let mut projects = Vec::new();
    let mut result = Report::new(Value::Null, String::new());
    match parsed.positional.as_slice() {
        [] => {
            let statuses = service.statuses();
            if statuses.is_empty() {
                lines.truncate(1);
                lines.push(text.cli_skill_no_projects.to_owned());
            }
            for (path, status) in statuses {
                match status {
                    Ok(status) => {
                        status_lines(&status, &mut lines);
                        projects.push(status_json(&status));
                    }
                    Err(error) => {
                        let message = error.to_string();
                        result = result.warn(fill(
                            text.cli_skill_failed,
                            &[("path", &shown(&path)), ("error", &message)],
                        ));
                        projects.push(json!({
                            "project": shown(&path),
                            "error": { "code": failure_code(&error), "message": message },
                        }));
                    }
                }
            }
        }
        [project] => {
            let status = service.status(&folder(project)?).map_err(failure)?;
            status_lines(&status, &mut lines);
            projects.push(status_json(&status));
        }
        [_, extra, ..] => return Err(extra_argument(extra)),
    }
    result.json = json!({
        "bundle": { "version": bundle.version, "commit": bundle.commit },
        "projects": projects,
    });
    result.text = lines.join("\n");
    Ok(result)
}

fn diff(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &[])?;
    let (project, file) = match parsed.positional.as_slice() {
        [project] => (folder(project)?, None),
        [project, file] => (folder(project)?, Some(normalize_file(file))),
        [] => return Err(Failure::usage(t().cli_missing_project)),
        [_, _, extra, ..] => return Err(extra_argument(extra)),
    };
    let bundle = bundle(cx)?;
    let service = SkillService {
        bundle: &bundle,
        dir: cx.dir,
    };
    let (path, diffs) = service.diff(&project, file.as_deref()).map_err(failure)?;
    let files: Vec<Value> = diffs
        .iter()
        .map(|item| json!({ "path": item.path, "diff": item.diff }))
        .collect();
    let human = if diffs.iter().all(|item| item.diff.is_empty()) {
        t().cli_skill_no_changes.to_owned()
    } else {
        diffs
            .iter()
            .map(|item| item.diff.trim_end())
            .collect::<Vec<_>>()
            .join("\n")
    };
    Ok(Report::new(
        json!({ "project": shown(&path), "files": files }),
        human,
    ))
}

fn pin(args: &[String], cx: &mut Context, pinned: bool) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &[])?;
    let project = one_project(&parsed)?;
    let bundle = bundle(cx)?;
    let service = SkillService {
        bundle: &bundle,
        dir: cx.dir,
    };
    let path = service.set_pinned(&project, pinned).map_err(failure)?;
    let template = if pinned {
        t().cli_skill_pinned
    } else {
        t().cli_skill_unpinned
    };
    Ok(Report::new(
        json!({ "project": shown(&path), "pinned": pinned }),
        fill(template, &[("path", &shown(&path))]),
    ))
}

fn list(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let text = t();
    let parsed = parse(args, &[], &[])?;
    if let Some(extra) = parsed.positional.first() {
        return Err(extra_argument(extra));
    }
    let bundle = bundle(cx)?;
    let service = SkillService {
        bundle: &bundle,
        dir: cx.dir,
    };
    let entries = service.projects();
    let projects: Vec<Value> = entries
        .iter()
        .map(|entry| json!({ "project": shown(&entry.path), "pinned": entry.pinned }))
        .collect();
    let human = if entries.is_empty() {
        text.cli_skill_no_projects.to_owned()
    } else {
        let rows: Vec<String> = entries
            .iter()
            .map(|entry| {
                let mark = if entry.pinned {
                    text.skill_state_pinned
                } else {
                    ""
                };
                format!("{} | {mark}", shown(&entry.path))
            })
            .collect();
        format!("{}\n{}", text.cli_skill_list_header, rows.join("\n"))
    };
    Ok(Report::new(json!({ "projects": projects }), human))
}
```

- [ ] **Step 6: 跑測試**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml`
Expected: 全部 PASS（包含 `cli::skill` 4 個與第 1 期的 `cli::keys`、`cli::tests`）。

- [ ] **Step 7: 檢查與手動確認**

Run：三個 Global Constraints 檢查指令（先 fmt）。接著用 Task 1 的套件確認真實的 `skill` 資料夾：

```powershell
.\package-windows.ps1
$env:GPUTW_MCP_INSTANCE = 'manual-skill'
$cli = 'dist/GPUtw-MCP/gputw-mcp-cli.exe'
$project = New-Item -ItemType Directory -Force (Join-Path $env:TEMP 'gputw-skill-manual')
& $cli skill install $project
& $cli --json skill status $project
Add-Content (Join-Path $project '.agents/skills/gputw/SKILL.md') 'local note'
& $cli skill update $project; "exit $LASTEXITCODE"
& $cli skill diff $project
& $cli skill update $project --force .agents/skills/gputw/SKILL.md
& $cli skill pin $project
& $cli skill list
& $cli skill update --all
cargo +1.91.0 build --locked --manifest-path tray/Cargo.toml --bin gputw-mcp-cli
& tray/target/debug/gputw-mcp-cli.exe skill list; "exit $LASTEXITCODE"
Remove-Item -Recurse -Force $project
Remove-Item Env:GPUTW_MCP_INSTANCE
Remove-Item -Recurse -Force (Join-Path $env:LOCALAPPDATA 'GPUtw-MCP\manual-skill') -ErrorAction SilentlyContinue
```

Expected：
1. `install` 印出兩行「已把 Skill 1.3.0 安裝到 .claude/skills/gputw（Claude Code）。」「…到 .agents/skills/gputw（Codex, Gemini CLI）。」（英文介面為 `Installed Skill 1.3.0 in …`）；專案裡有 `.claude\commands\gputw-debug.md` 等 4 個指令檔，沒有 `mcp\`。
2. `status` 的 JSON 中 `state` 為 `latest`。
3. 加入一行後 `update` 結束碼 0，stderr 列出 `.agents/skills/gputw/SKILL.md` 為保留的本地修改；`diff` 顯示 `-local note`。
4. `--force` 之後檔案恢復成套件內版本；`pin` 後 `list` 顯示「已釘選」，`update --all` 印出「略過已釘選的專案：…」。
5. `cargo test` 與 `cargo clippy` 不會產生 debug 執行檔，所以先用 `cargo build` 建出來；`tray/target/debug` 旁沒有 `skill` 資料夾，所以最後一個 `skill list` 印出 `skill_bundle_unavailable` 訊息並 `exit 1`。

- [ ] **Step 8: Commit**

```powershell
git add tray/src/text.rs tray/src/cli/mod.rs tray/src/cli/testing.rs tray/src/cli/skill.rs
git commit -m "Add gputw-mcp-cli skill commands" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 8: 管理視窗的「Skill」分頁

分頁列加入第二個分頁「Skill」。切到 Skill 分頁時，金鑰分頁的控制項全部隱藏，改顯示說明、專案清單（專案資料夾｜AI 工具｜版本｜狀態）與五個按鈕：安裝到資料夾…｜更新｜全部更新｜釘選／解除釘選｜開啟資料夾。「安裝到資料夾…」用 `SHBrowseForFolderW` 選資料夾，再用模態表單勾選 AI 工具（預設三者全選）。「更新」更新選取的專案（即使已釘選，因為這是指定該專案的更新）；「全部更新」略過釘選的專案。安裝或更新保留本地修改時，訊息框列出保留的檔案。

**Files:**
- Modify: `tray/Cargo.toml`（feature `Win32_System_Com`、`Win32_UI_Shell_Common`）, `tray/src/text.rs`, `tray/src/gui/mod.rs`, `tray/src/gui/manager.rs`
- Create: `tray/src/gui/skill_tab.rs`

**Interfaces:**
- Consumes: Task 6 的 `SkillService`、`ProjectStatus`、`ProjectReport`、`SkillError`；Task 2 的 `Bundle::beside_exe`、`Agent`、`labels`；第 1 期的 `gui::form::{Controls, Form, Rect, run_modal}`、`gui::dialogs::ok_cancel`、`gui::list::{add_columns, set_rows, selected, select}`、`gui::busy`、`win::{message_box, wide}`、`manager.rs` 的 `Manager`（欄位 `services: Services`，`Services { pub dir: DataDir, … }`）、常數 `TAB`、`ALL_CONTROLS`（第一個元素是 `TAB`）、`KEY_LIST`、方法 `layout`、`notify`、`command`、`rescale`、`resize_client`。
- Produces:
  - `gputw_mcp::gui::skill_tab::SkillTab`（`pub(crate)`）：`new() -> SkillTab`、`owns(id: i32) -> bool`、`build(&self, &Controls)`、`show(&self, &Controls, visible: bool)`、`layout(&self, &Controls, top: i32) -> i32`、`reload(&mut self, &Controls, &DataDir)`、`update_buttons(&self, &Controls)`、`command(&mut self, &Controls, &DataDir, id: i32)`。
  - 控制項 id：`INTRO = 40`、`NOTE = 41`、`LIST = 42`、`INSTALL = 43`、`UPDATE = 44`、`UPDATE_ALL = 45`、`PIN = 46`、`OPEN = 47`、`CONTROLS: [i32; 8]`；AI 工具表單用 300-304。
  - 新字串：`tab_skill`、`skill_intro`、`skill_column_project`、`skill_column_agents`、`skill_column_version`、`button_skill_install`、`button_skill_update`、`button_skill_update_all`、`button_pin`、`button_unpin`、`button_open_folder`、`skill_pick_folder`、`skill_pick_folder_failed`、`skill_agents_title`、`skill_agents_label`、`skill_agents_none`、`skill_installed_notice`、`skill_updated_notice`、`skill_kept_notice`、`skill_updated_all_notice`、`skill_failed_notice`。

我確認過 `windows-sys` 0.61.2：`SHBrowseForFolderW`、`SHGetPathFromIDListEx`、`BROWSEINFOW`（含 `Default`）需要 `Win32_UI_Shell_Common`，`GPFIDL_DEFAULT` 在 `Win32::UI::Shell`、不另外需要 feature；`CoInitializeEx`、`CoUninitialize`、`CoTaskMemFree`、`COINIT_APARTMENTTHREADED`、`COINIT_DISABLE_OLE1DDE` 需要 `Win32_System_Com`；`ShellExecuteW`、`BIF_NEWDIALOGSTYLE`、`BIF_RETURNONLYFSDIRS` 在既有的 `Win32_UI_Shell`；`TCM_GETCURSEL`、`TCN_SELCHANGE`（`u32`）在第 1 期已開的 `Win32_UI_Controls`。資料夾路徑用 `SHGetPathFromIDListEx` 與 32,768 字元的緩衝區取得，超過 `MAX_PATH` 的長路徑也能選；取不到路徑時顯示 `skill_pick_folder_failed`，不會靜默略過。新增 feature 不會改變 `Cargo.lock`。

- [ ] **Step 1: feature、字串、模組**

在 `tray/Cargo.toml` 的 `windows-sys` feature 清單加入 `"Win32_System_Com"` 與 `"Win32_UI_Shell_Common"`。

在 `tray/src/text.rs` 的 `texts!` 最後加入：

```rust
    tab_skill: "Skill", "Skill";
    skill_intro: "把 GPUtw 官方 Skill 安裝到專案資料夾，讓 Claude Code、Codex 與 Gemini CLI 學會使用 GPUtw。更新時會保留你修改過的檔案。", "Install the official GPUtw Skill in a project folder so that Claude Code, Codex and Gemini CLI learn how to use GPUtw. Updates keep the files you have changed.";
    skill_column_project: "專案資料夾", "Project folder";
    skill_column_agents: "AI 工具", "AI tools";
    skill_column_version: "版本", "Version";
    button_skill_install: "安裝到資料夾…", "Install in folder…";
    button_skill_update: "更新", "Update";
    button_skill_update_all: "全部更新", "Update all";
    button_pin: "釘選", "Pin";
    button_unpin: "解除釘選", "Unpin";
    button_open_folder: "開啟資料夾", "Open folder";
    skill_pick_folder: "選擇要安裝 Skill 的專案資料夾", "Choose the project folder for the Skill";
    skill_pick_folder_failed: "無法取得所選資料夾的路徑。請選擇磁碟或網路共用上的一般資料夾。", "Could not get the path of the chosen folder. Choose a regular folder on a drive or network share.";
    skill_agents_title: "選擇 AI 工具", "Choose AI tools";
    skill_agents_label: "要為哪些 AI 工具安裝 Skill？Codex 與 Gemini CLI 共用 .agents\\skills\\gputw。", "Which AI tools should get the Skill? Codex and Gemini CLI share .agents\\skills\\gputw.";
    skill_agents_none: "請至少選擇一個 AI 工具。", "Choose at least one AI tool.";
    skill_installed_notice: "已把 Skill {version} 安裝到 {path}。", "Installed Skill {version} in {path}.";
    skill_updated_notice: "已把 {path} 更新到 Skill {version}。", "Updated {path} to Skill {version}.";
    skill_kept_notice: "以下檔案有本地修改，已保留：\n{files}", "These files have local changes and were kept:\n{files}";
    skill_updated_all_notice: "已更新 {count} 個專案，略過 {skipped} 個已釘選的專案。", "Updated {count} projects and skipped {skipped} pinned projects.";
    skill_failed_notice: "無法更新 {path}：{error}", "Could not update {path}: {error}";
```

在 `tray/src/gui/mod.rs` 的模組宣告加入 `pub mod skill_tab;`（依字母順序，放在 `pub mod manager;` 之後）。

- [ ] **Step 2: 寫 Skill 分頁**

建立 `tray/src/gui/skill_tab.rs`：

```rust
//! The Skill tab of the GPUtw MCP manager window.

use crate::data::DataDir;
use crate::gui::dialogs::ok_cancel;
use crate::gui::form::{run_modal, Controls, Form, Rect};
use crate::gui::{busy, list};
use crate::skill::bundle::Bundle;
use crate::skill::engine::{ProjectReport, ProjectStatus, SkillError, SkillService};
use crate::skill::layout::{labels, Agent};
use crate::skill::plan::Force;
use crate::text::{fill, t};
use crate::win::{message_box, wide};
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::ptr::null;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
};
use windows_sys::Win32::UI::Controls::{
    LVS_NOSORTHEADER, LVS_REPORT, LVS_SHOWSELALWAYS, LVS_SINGLESEL, WC_LISTVIEWW,
};
use windows_sys::Win32::UI::Shell::{
    SHBrowseForFolderW, SHGetPathFromIDListEx, ShellExecuteW, BIF_NEWDIALOGSTYLE,
    BIF_RETURNONLYFSDIRS, BROWSEINFOW, GPFIDL_DEFAULT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MB_ICONINFORMATION, MB_ICONWARNING, SW_SHOWNORMAL, WS_EX_CLIENTEDGE, WS_TABSTOP,
};

pub(crate) const INTRO: i32 = 40;
pub(crate) const NOTE: i32 = 41;
pub(crate) const LIST: i32 = 42;
pub(crate) const INSTALL: i32 = 43;
pub(crate) const UPDATE: i32 = 44;
pub(crate) const UPDATE_ALL: i32 = 45;
pub(crate) const PIN: i32 = 46;
pub(crate) const OPEN: i32 = 47;
pub(crate) const CONTROLS: [i32; 8] = [INTRO, NOTE, LIST, INSTALL, UPDATE, UPDATE_ALL, PIN, OPEN];
const BUTTONS: [i32; 5] = [INSTALL, UPDATE, UPDATE_ALL, PIN, OPEN];
const WIDTH: i32 = 720;
const HIDDEN: Rect = (0, 0, 0, 0);

const AGENT_LABEL: i32 = 300;
const AGENT_ERROR: i32 = 301;
const AGENT_BOXES: [i32; 3] = [302, 303, 304];
const AGENT_WIDTH: i32 = 420;

struct Row {
    path: PathBuf,
    pinned: bool,
    cells: Vec<String>,
}

impl Row {
    fn new(path: PathBuf, status: Result<ProjectStatus, SkillError>) -> Self {
        let text = t();
        let shown = path.display().to_string();
        match status {
            Ok(status) => Self {
                pinned: status.pinned,
                cells: vec![
                    shown,
                    labels(&status.agents()),
                    status.version_label(text),
                    status.state().label(text).to_owned(),
                ],
                path,
            },
            Err(error) => Self {
                pinned: false,
                cells: vec![shown, String::new(), String::new(), error.to_string()],
                path,
            },
        }
    }
}

pub(crate) struct SkillTab {
    bundle: Result<Bundle, String>,
    rows: Vec<Row>,
}

impl SkillTab {
    pub(crate) fn new() -> Self {
        let bundle = Bundle::beside_exe().map_err(|error| {
            fill(
                t().skill_bundle_unavailable,
                &[("error", &error.to_string())],
            )
        });
        Self {
            bundle,
            rows: Vec::new(),
        }
    }

    pub(crate) fn owns(id: i32) -> bool {
        CONTROLS.contains(&id)
    }

    pub(crate) fn build(&self, ui: &Controls) {
        let text = t();
        ui.label(INTRO, text.skill_intro, HIDDEN);
        let note = self.bundle.as_ref().err().map_or("", String::as_str);
        ui.label(NOTE, note, HIDDEN);
        let projects = ui.add(
            WC_LISTVIEWW,
            "",
            WS_TABSTOP | LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | LVS_NOSORTHEADER,
            WS_EX_CLIENTEDGE,
            LIST,
            HIDDEN,
        );
        list::add_columns(
            projects,
            ui,
            &[
                (text.skill_column_project, 300),
                (text.skill_column_agents, 150),
                (text.skill_column_version, 140),
                (text.column_status, 94),
            ],
        );
        let labels = [
            text.button_skill_install,
            text.button_skill_update,
            text.button_skill_update_all,
            text.button_pin,
            text.button_open_folder,
        ];
        for (id, label) in BUTTONS.into_iter().zip(labels) {
            ui.button(id, label, HIDDEN, false);
        }
    }

    pub(crate) fn show(&self, ui: &Controls, visible: bool) {
        for id in CONTROLS {
            ui.show(id, visible);
        }
        if visible {
            ui.show(NOTE, self.bundle.is_err());
        }
    }

    /// Places the controls from `top` down and returns the bottom edge, at 96 DPI.
    pub(crate) fn layout(&self, ui: &Controls, top: i32) -> i32 {
        let inner = WIDTH - 32;
        let mut y = top;
        ui.place(INTRO, (16, y, inner, 36));
        y += 42;
        if self.bundle.is_err() {
            ui.place(NOTE, (16, y, inner, 36));
            y += 42;
        }
        ui.place(LIST, (16, y, inner, 300));
        y += 308;
        for (index, id) in BUTTONS.into_iter().enumerate() {
            ui.place(id, (16 + index as i32 * 136, y, 130, 28));
        }
        y + 40
    }

    pub(crate) fn reload(&mut self, ui: &Controls, dir: &DataDir) {
        let selected = self.selected(ui).map(|row| row.path.clone());
        // Hashing every managed file can be slow on network shares or with many projects, so
        // it runs off the UI thread like the other Skill commands.
        let statuses = match &self.bundle {
            Ok(bundle) => {
                let service = SkillService { bundle, dir };
                busy(ui.window, || service.statuses())
            }
            Err(_) => Vec::new(),
        };
        self.rows = statuses
            .into_iter()
            .map(|(path, status)| Row::new(path, status))
            .collect();
        let cells: Vec<Vec<String>> = self.rows.iter().map(|row| row.cells.clone()).collect();
        list::set_rows(ui.item(LIST), &cells);
        let index = selected.and_then(|path| self.rows.iter().position(|row| row.path == path));
        if let Some(index) = index {
            list::select(ui.item(LIST), index);
        }
        self.update_buttons(ui);
    }

    pub(crate) fn update_buttons(&self, ui: &Controls) {
        let ready = self.bundle.is_ok();
        let row = self.selected(ui);
        ui.enable(INSTALL, ready);
        ui.enable(UPDATE_ALL, ready && !self.rows.is_empty());
        ui.enable(UPDATE, ready && row.is_some());
        ui.enable(PIN, ready && row.is_some());
        ui.enable(OPEN, row.is_some());
        let text = t();
        let pin = if row.is_some_and(|row| row.pinned) {
            text.button_unpin
        } else {
            text.button_pin
        };
        ui.set_text(PIN, pin);
    }

    pub(crate) fn command(&mut self, ui: &Controls, dir: &DataDir, id: i32) {
        if id == OPEN {
            self.open_folder(ui);
            return;
        }
        let Ok(bundle) = self.bundle.clone() else {
            return;
        };
        let service = SkillService {
            bundle: &bundle,
            dir,
        };
        match id {
            INSTALL => self.install(ui, &service),
            UPDATE => self.update(ui, &service),
            UPDATE_ALL => self.update_all(ui, &service),
            PIN => self.toggle_pin(ui, &service),
            _ => return,
        }
        self.reload(ui, dir);
    }

    fn selected(&self, ui: &Controls) -> Option<&Row> {
        list::selected(ui.item(LIST)).and_then(|index| self.rows.get(index))
    }

    fn install(&self, ui: &Controls, service: &SkillService) {
        let text = t();
        let Some(folder) = pick_folder(ui.window, text.skill_pick_folder) else {
            return;
        };
        let Some(agents) = choose_agents(ui.window) else {
            return;
        };
        match busy(ui.window, || service.install(&folder, &agents)) {
            Ok(report) => {
                let message = fill(
                    text.skill_installed_notice,
                    &[
                        ("version", &report.version),
                        ("path", &report.path.display().to_string()),
                    ],
                );
                notify(ui, &with_kept(message, &[&report]), false);
            }
            Err(error) => notify(ui, &error.to_string(), true),
        }
    }

    fn update(&self, ui: &Controls, service: &SkillService) {
        let Some(path) = self.selected(ui).map(|row| row.path.clone()) else {
            return;
        };
        match busy(ui.window, || service.update(&path, &Force::Nothing)) {
            Ok(report) => {
                let message = fill(
                    t().skill_updated_notice,
                    &[
                        ("path", &report.path.display().to_string()),
                        ("version", &report.version),
                    ],
                );
                notify(ui, &with_kept(message, &[&report]), false);
            }
            Err(error) => notify(ui, &error.to_string(), true),
        }
    }

    fn update_all(&self, ui: &Controls, service: &SkillService) {
        let text = t();
        let outcome = busy(ui.window, || service.update_all(&Force::Nothing));
        let mut message = fill(
            text.skill_updated_all_notice,
            &[
                ("count", &outcome.updated.len().to_string()),
                ("skipped", &outcome.skipped.len().to_string()),
            ],
        );
        for (path, error) in &outcome.failed {
            message.push('\n');
            message.push_str(&fill(
                text.skill_failed_notice,
                &[
                    ("path", &path.display().to_string()),
                    ("error", &error.to_string()),
                ],
            ));
        }
        let reports: Vec<&ProjectReport> = outcome.updated.iter().collect();
        notify(
            ui,
            &with_kept(message, &reports),
            !outcome.failed.is_empty(),
        );
    }

    fn toggle_pin(&self, ui: &Controls, service: &SkillService) {
        let Some(row) = self.selected(ui) else {
            return;
        };
        if let Err(error) = service.set_pinned(&row.path, !row.pinned) {
            notify(ui, &error.to_string(), true);
        }
    }

    fn open_folder(&self, ui: &Controls) {
        let Some(row) = self.selected(ui) else {
            return;
        };
        let verb = wide("open");
        let folder = wide(&row.path.display().to_string());
        unsafe {
            ShellExecuteW(
                ui.window,
                verb.as_ptr(),
                folder.as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            )
        };
    }
}

/// Appends the kept files of every report, each with its project folder.
fn with_kept(mut message: String, reports: &[&ProjectReport]) -> String {
    let files: Vec<String> = reports
        .iter()
        .flat_map(|report| {
            report
                .kept()
                .into_iter()
                .map(|file| format!("{} › {file}", report.path.display()))
        })
        .collect();
    if !files.is_empty() {
        message.push_str("\n\n");
        message.push_str(&fill(
            t().skill_kept_notice,
            &[("files", &files.join("\n"))],
        ));
    }
    message
}

fn notify(ui: &Controls, message: &str, warning: bool) {
    let style = if warning {
        MB_ICONWARNING
    } else {
        MB_ICONINFORMATION
    };
    message_box(ui.window, t().manager_title, message, style);
}

/// The classic folder picker; it needs only shell32 and COM, both from System32.
fn pick_folder(owner: HWND, title: &str) -> Option<PathBuf> {
    let title = wide(title);
    let flags = (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32;
    let initialized = unsafe { CoInitializeEx(null(), flags) } >= 0;
    let info = BROWSEINFOW {
        hwndOwner: owner,
        lpszTitle: title.as_ptr(),
        ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
        ..Default::default()
    };
    let chosen = unsafe { SHBrowseForFolderW(&info) };
    let mut folder = None;
    if !chosen.is_null() {
        // Long paths do not fit MAX_PATH; 32,767 characters is the Windows maximum.
        let mut buffer = vec![0u16; 32_768];
        let found = unsafe {
            SHGetPathFromIDListEx(
                chosen,
                buffer.as_mut_ptr(),
                buffer.len() as u32,
                GPFIDL_DEFAULT,
            )
        };
        if found == 0 {
            message_box(
                owner,
                t().manager_title,
                t().skill_pick_folder_failed,
                MB_ICONWARNING,
            );
        } else {
            let length = buffer
                .iter()
                .position(|unit| *unit == 0)
                .unwrap_or(buffer.len());
            folder = Some(PathBuf::from(OsString::from_wide(&buffer[..length])));
        }
        unsafe { CoTaskMemFree(chosen.cast_const().cast()) };
    }
    if initialized {
        unsafe { CoUninitialize() };
    }
    folder
}

struct AgentForm {
    agents: Vec<Agent>,
}

impl Form for AgentForm {
    fn title(&self) -> String {
        t().skill_agents_title.to_owned()
    }

    fn size(&self) -> (i32, i32) {
        (AGENT_WIDTH, 200)
    }

    fn create(&mut self, ui: &Controls) {
        let text = t();
        ui.label(
            AGENT_LABEL,
            text.skill_agents_label,
            (16, 16, AGENT_WIDTH - 32, 36),
        );
        for (index, (id, agent)) in AGENT_BOXES.into_iter().zip(Agent::ALL).enumerate() {
            let top = 58 + index as i32 * 24;
            ui.checkbox(id, agent.label(), (16, top, AGENT_WIDTH - 32, 20), true);
        }
        ui.label(AGENT_ERROR, "", (16, 132, AGENT_WIDTH - 32, 18));
        ok_cancel(ui, 156, AGENT_WIDTH, text.button_ok);
        ui.focus(AGENT_BOXES[0]);
    }

    fn accept(&mut self, ui: &Controls) -> bool {
        self.agents = AGENT_BOXES
            .into_iter()
            .zip(Agent::ALL)
            .filter(|(id, _)| ui.checked(*id))
            .map(|(_, agent)| agent)
            .collect();
        if self.agents.is_empty() {
            ui.set_text(AGENT_ERROR, t().skill_agents_none);
            return false;
        }
        true
    }
}

/// Claude Code, Codex and Gemini CLI, all checked at first.
fn choose_agents(owner: HWND) -> Option<Vec<Agent>> {
    let mut form = AgentForm { agents: Vec::new() };
    run_modal(owner, &mut form).then_some(form.agents)
}

#[cfg(test)]
mod tests {
    use super::with_kept;
    use crate::skill::engine::{CopyReport, CopyResult, ProjectReport};
    use crate::skill::layout::{Agent, CopyKind};
    use crate::skill::plan::{Action, Step};
    use crate::text::{fill, t};
    use std::path::PathBuf;

    #[test]
    fn kept_files_are_listed_with_their_project() {
        let report = ProjectReport {
            path: PathBuf::from(r"C:\work\demo"),
            version: "1.4.0".into(),
            copies: vec![CopyReport {
                kind: CopyKind::Agents,
                agents: vec![Agent::Codex],
                result: CopyResult::Updated,
                steps: vec![Step {
                    dest: ".agents/skills/gputw/SKILL.md".into(),
                    action: Action::KeepChanged,
                    source: Some("SKILL.md".into()),
                    recorded: None,
                }],
            }],
        };
        let files = r"C:\work\demo › .agents/skills/gputw/SKILL.md";
        assert_eq!(
            with_kept("done".into(), &[&report]),
            format!(
                "done\n\n{}",
                fill(t().skill_kept_notice, &[("files", files)])
            )
        );
        assert_eq!(with_kept("done".into(), &[]), "done");
    }
}
```

- [ ] **Step 3: 跑測試確認新模組可編譯**

Run: `cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml -- gui::skill_tab`
Expected: `kept_files_are_listed_with_their_project` PASS；此時會有 `SkillTab` 未使用的 dead code 警告，Step 4 接上管理視窗後消失。

- [ ] **Step 4: 接上管理視窗**

在 `tray/src/gui/manager.rs`：

1. import 區加入：

```rust
use crate::gui::skill_tab::{self, SkillTab};
use windows_sys::Win32::UI::Controls::{TCM_GETCURSEL, TCN_SELCHANGE};
```

2. `pub(crate) struct Manager` 的 `pub(crate) launcher: PathBuf,` 之後加入：

```rust
    tab: usize,
    skill: SkillTab,
```

3. `Manager::create` 裡 `let mut manager = Self { … }` 的 `launcher,` 之後加入：

```rust
            tab: 0,
            skill: SkillTab::new(),
```

4. `fn build` 裡把 `list::add_tab(tab, 0, text.tab_keys);` 換成：

```rust
        list::add_tab(tab, 0, text.tab_keys);
        list::add_tab(tab, 1, text.tab_skill);
```

並在 `build` 的最後（連線清單 `list::add_columns(connections, …);` 之後）加入：

```rust
        self.skill.build(ui);
```

5. `fn layout` 開頭的

```rust
        let ui = &self.ui;
        let inner = WIDTH - 32;
        ui.place(TAB, (12, 8, WIDTH - 24, 28));
        let mut y = 44;
```

換成：

```rust
        let ui = &self.ui;
        ui.place(TAB, (12, 8, WIDTH - 24, 28));
        let keys = self.tab == 0;
        for id in &ALL_CONTROLS[1..] {
            ui.show(*id, keys);
        }
        self.skill.show(ui, !keys);
        if !keys {
            let bottom = self.skill.layout(ui, 44);
            self.resize_client(bottom);
            return;
        }
        let inner = WIDTH - 32;
        let mut y = 44;
```

金鑰分頁後面的程式會再依狀態隱藏橫幅、匯入按鈕與三步驟引導，所以這裡先全部顯示即可。

6. `fn command` 換成：

```rust
    fn command(&mut self, id: i32) {
        match id {
            ADD => self.add_key(),
            ROTATE => self.rotate_key(),
            RENAME => self.rename_key(),
            SET_DEFAULT => self.set_default(),
            REMOVE => self.remove_key(),
            CHECK => self.check(),
            CONNECT => self.connect(),
            IMPORT => self.import_legacy(),
            id if SkillTab::owns(id) => {
                self.skill.command(&self.ui, &self.services.dir, id);
            }
            _ => {}
        }
    }
```

7. `fn notify` 裡

```rust
        if id == KEY_LIST && header.code == LVN_ITEMCHANGED {
            self.update_buttons();
        }
```

之後加入：

```rust
        if id == skill_tab::LIST && header.code == LVN_ITEMCHANGED {
            self.skill.update_buttons(&self.ui);
        }
        if id == TAB && header.code == TCN_SELCHANGE {
            let index = unsafe { SendMessageW(self.ui.item(TAB), TCM_GETCURSEL, 0, 0) };
            self.tab = usize::try_from(index).unwrap_or(0);
            if self.tab == 1 {
                self.skill.reload(&self.ui, &self.services.dir);
            }
            self.layout();
        }
```

8. `fn rescale` 裡 `for id in ALL_CONTROLS { self.ui.refont(id); }` 之後加入：

```rust
        for id in skill_tab::CONTROLS {
            self.ui.refont(id);
        }
```

- [ ] **Step 5: 檢查**

Run：三個 Global Constraints 檢查指令（先 fmt）。Expected：全部通過，沒有 dead code 警告。

- [ ] **Step 6: 手動確認**

```powershell
.\package-windows.ps1
$env:GPUTW_MCP_INSTANCE = 'manual-skill-ui'
$project = New-Item -ItemType Directory -Force (Join-Path $env:TEMP 'gputw-skill-ui')
Start-Process dist/GPUtw-MCP/gputw-mcp.exe
```

依序確認：
1. 分頁列有「金鑰」「Skill」兩個分頁；切到「Skill」時金鑰清單、連線狀態等控制項全部消失，換成說明、專案清單與五個按鈕；切回「金鑰」時恢復原狀（橫幅與三步驟引導依狀態顯示）。
2. 「安裝到資料夾…」開出資料夾選擇視窗；選 `%TEMP%\gputw-skill-ui` 後出現「選擇 AI 工具」表單，三個勾選框預設都勾；全部取消後按「確定」時顯示「請至少選擇一個 AI 工具。」。只勾 Codex 後安裝，訊息框顯示「已把 Skill 1.3.0 安裝到 …」，清單出現該專案，AI 工具欄為 `Codex`、狀態為「最新」。
3. 用記事本在 `.agents\skills\gputw\SKILL.md` 加一行後回到視窗，切到「金鑰」再切回「Skill」，版本欄顯示「1.3.0（1 個檔案保留本地修改）」、狀態「有本地修改」；按「更新」，訊息框列出保留的 `.agents/skills/gputw/SKILL.md`，檔案內容不變。
4. 按「釘選」後按鈕文字變成「解除釘選」、狀態變成「已釘選」；按「全部更新」顯示「已更新 0 個專案，略過 1 個已釘選的專案。」。
5. 「開啟資料夾」在檔案總管開啟專案資料夾。
6. 把視窗拖到不同縮放比例的螢幕，Skill 分頁的字型與版面跟著縮放。
7. 把 `dist/GPUtw-MCP/skill` 暫時改名後重新開啟管理視窗：Skill 分頁顯示 `skill_bundle_unavailable` 訊息，「安裝到資料夾…」「更新」「全部更新」「釘選」停用。測完改回原名。

清理：

```powershell
Remove-Item -Recurse -Force $project
Remove-Item Env:GPUTW_MCP_INSTANCE
Remove-Item -Recurse -Force (Join-Path $env:LOCALAPPDATA 'GPUtw-MCP\manual-skill-ui') -ErrorAction SilentlyContinue
```

- [ ] **Step 7: Commit**

```powershell
git add tray/Cargo.toml tray/src/text.rs tray/src/gui/mod.rs tray/src/gui/skill_tab.rs tray/src/gui/manager.rs
git commit -m "Add the Skill tab to the GPUtw MCP manager" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 9: 整合測試與 README

**Files:**
- Modify: `tests/test_portable.py`
- Modify: `README.md`, `README.zh-TW.md`, `README.ja.md`, `README.ko.md`

**Interfaces:**
- Consumes: 第 1 期 Task 21 加入的 `CLI`、`isolated_env`、`run_cli(instance, *arguments, stdin=None)`（自動加上 `--json`）；Task 1 的套件 `skill\`；Task 7 的 CLI 輸出格式。
- Produces: `SkillInstallTests`（2 個測試）；四種語言的 README 說明 Skill 安裝。

- [ ] **Step 1: 寫整合測試**

在 `tests/test_portable.py`：

1. import 區在 `import subprocess` 之後加入 `import tempfile`（`shutil` 已由第 1 期加入）。
2. 在 `if __name__ == "__main__":` 之前加入：

```python
@unittest.skipUnless(os.name == "nt", "This integration test requires Windows.")
class SkillInstallTests(unittest.TestCase):
    def setUp(self):
        self.assertTrue(CLI.is_file(), f"CLI not found at {CLI}")
        self.bundle = EXE.parent / "skill"
        self.instance = f"test-{uuid4().hex}"
        self.project = Path(tempfile.mkdtemp(prefix="gputw-skill-")).resolve()
        self.addCleanup(shutil.rmtree, self.project, ignore_errors=True)
        self.addCleanup(
            shutil.rmtree,
            Path(os.environ["LOCALAPPDATA"]) / "GPUtw-MCP" / self.instance,
            ignore_errors=True,
        )

    def skill(self, *arguments):
        result = run_cli(self.instance, "skill", *arguments)
        return result.returncode, json.loads(result.stdout), result.stderr

    def test_install_update_pin_and_list(self):
        pins = json.loads(EXE.with_name("upstream.json").read_text(encoding="utf-8-sig"))["skill"]
        code, installed, stderr = self.skill("install", str(self.project))
        self.assertEqual(code, 0, stderr)
        self.assertEqual(installed["version"], pins["version"])
        claude = self.project / ".claude" / "skills" / "gputw"
        agents = self.project / ".agents" / "skills" / "gputw"
        for pin in pins["files"]:
            relative = Path(*pin["path"].split("/"))
            self.assertEqual((claude / relative).read_bytes(), (self.bundle / relative).read_bytes())
            self.assertTrue((agents / relative).is_file(), pin["path"])
        commands = [pin["path"].split("/")[-1] for pin in pins["files"]
                    if pin["path"].startswith("commands/gputw-")]
        self.assertTrue(commands)
        for name in commands:
            self.assertTrue((self.project / ".claude" / "commands" / name).is_file(), name)
        self.assertFalse((claude / "mcp").exists())
        marker = json.loads((agents / ".gputw-skill.json").read_text(encoding="utf-8"))
        self.assertEqual(marker["skill"]["commit"], pins["commit"])
        self.assertEqual(marker["agents"], ["codex", "gemini"])

        skill_md = agents / "SKILL.md"
        skill_md.write_text("local notes\n", encoding="utf-8")
        _, status, _ = self.skill("status", str(self.project))
        self.assertEqual(status["projects"][0]["state"], "local-changes")
        _, diff, _ = self.skill("diff", str(self.project))
        self.assertIn("-local notes", diff["files"][0]["diff"])
        code, kept, stderr = self.skill("update", str(self.project))
        self.assertEqual(code, 0, stderr)
        self.assertIn(".agents/skills/gputw/SKILL.md", kept["projects"][0]["copies"][1]["kept"])
        self.assertEqual(skill_md.read_text(encoding="utf-8"), "local notes\n")
        code, _, stderr = self.skill(
            "update", str(self.project), "--force", ".agents/skills/gputw/SKILL.md"
        )
        self.assertEqual(code, 0, stderr)
        self.assertEqual(skill_md.read_bytes(), (self.bundle / "SKILL.md").read_bytes())

        self.assertTrue(self.skill("pin", str(self.project))[1]["pinned"])
        _, listed, _ = self.skill("list")
        self.assertEqual(
            [(Path(item["project"]), item["pinned"]) for item in listed["projects"]],
            [(self.project, True)],
        )
        _, bulk, _ = self.skill("update", "--all")
        self.assertEqual([Path(path) for path in bulk["skipped"]], [self.project])

    def test_folders_without_a_marker_are_refused(self):
        clone = self.project / ".agents" / "skills" / "gputw"
        clone.mkdir(parents=True)
        (clone / "SKILL.md").write_text("my clone", encoding="utf-8")
        code, result, _ = self.skill("install", str(self.project), "--agent", "codex")
        self.assertEqual(code, 1)
        self.assertEqual(result["error"]["code"], "unmanaged")
        self.assertEqual((clone / "SKILL.md").read_text(encoding="utf-8"), "my clone")
        self.assertEqual(self.skill("list")[1]["projects"], [])
```

- [ ] **Step 2: 打包並跑測試**

```powershell
.\package-windows.ps1
python -m unittest tests.test_portable.SkillInstallTests -v
```

Expected：2 個測試 PASS。若 `test_install_update_pin_and_list` 在第一個 `assertEqual(code, 0, …)` 失敗並顯示 `skill_bundle_unavailable`，確認 `dist/GPUtw-MCP/skill/SKILL.md` 存在（Task 1）。

- [ ] **Step 3: 更新 README.md**

1. 在 `## Security notes` 標題之前（「Quick start」小節最後）加入：

````markdown
### GPUtw Skill

The package includes the official GPUtw Skill at the release pinned in `upstream.json`, which teaches AI assistants how to use GPUtw. Install it into a project from the **Skill** tab of GPUtw MCP Manager with **Install in folder…**, or from PowerShell:

```powershell
.\gputw-mcp-cli.exe skill install C:\work\my-project
.\gputw-mcp-cli.exe skill status
.\gputw-mcp-cli.exe skill update --all
```

| AI tool | Location in the project |
| --- | --- |
| Claude Code | `.claude\skills\gputw\`, with `commands\gputw-*.md` also copied to `.claude\commands\` |
| Codex, Gemini CLI | `.agents\skills\gputw\` (one shared copy) |

Use `--agent claude,codex,gemini` to choose the tools; all three are the default. Each copy has a `.gputw-skill.json` file that records what was installed, so you can commit the copy and teammates can update it the same way. An update replaces only files you have not changed: it keeps your local changes, does not restore files you deleted, and never touches files you added. `skill diff` shows your changes against the packaged version, and `--force <file>` or `--force-all` overwrites them. `skill pin` makes `skill update --all` skip a project. Folders without `.gputw-skill.json`, such as your own clone of the Skill, are never modified. To get a newer Skill, install a newer package.
````

2. 在「Security notes」清單最後加入：

```markdown
- Skill installation writes only to `.claude\skills\gputw\`, `.claude\commands\gputw-*.md` and `.agents\skills\gputw\` inside the chosen project. It refuses symbolic links and junctions, and checks every packaged Skill file against the SHA-256 pinned in `upstream.json`.
```

3. 在 `## Contributing` 標題之前（「Build and test」最後一段之後）加入：

```markdown
The package also contains `skill\`, the Skill files pinned in `upstream.json`. The integration test also installs, changes and updates the Skill in a temporary project.
```

- [ ] **Step 4: 更新 README.zh-TW.md**

1. 在 `## 安全注意事項` 標題之前加入：

````markdown
### GPUtw Skill

套件內附 `upstream.json` 固定版本的 GPUtw 官方 Skill，讓 AI 助理學會使用 GPUtw。可以在「GPUtw MCP 管理」的「Skill」分頁按「安裝到資料夾…」安裝到專案，也可以在 PowerShell 執行：

```powershell
.\gputw-mcp-cli.exe skill install C:\work\my-project
.\gputw-mcp-cli.exe skill status
.\gputw-mcp-cli.exe skill update --all
```

| AI 工具 | 專案中的位置 |
| --- | --- |
| Claude Code | `.claude\skills\gputw\`；`commands\gputw-*.md` 另外複製到 `.claude\commands\` |
| Codex、Gemini CLI | `.agents\skills\gputw\`（兩者共用一份） |

用 `--agent claude,codex,gemini` 選擇 AI 工具，預設三者全選。每個 Skill 副本都有 `.gputw-skill.json` 記錄安裝了哪些檔案，所以可以把副本提交到 git，隊友也能用同樣方式更新。更新時只取代你沒改過的檔案：保留本地修改、不放回你刪掉的檔案，也不碰你自己新增的檔案。`skill diff` 列出本地修改與套件內版本的差異，加上 `--force <檔案>` 或 `--force-all` 才會覆蓋。用 `skill pin` 釘選的專案在 `skill update --all` 時略過。沒有 `.gputw-skill.json` 的資料夾（例如你自己 clone 的 Skill）一律不會更動。要取得新版 Skill，請換用新版套件。
````

2. 在「安全注意事項」清單最後加入：

```markdown
- Skill 安裝只寫入所選專案中的 `.claude\skills\gputw\`、`.claude\commands\gputw-*.md` 與 `.agents\skills\gputw\`，拒絕符號連結與 junction，並以 `upstream.json` 固定的 SHA-256 檢查套件內每個 Skill 檔案。
```

3. 在 `## 貢獻與問題回報` 標題之前加入：

```markdown
套件也包含 `skill\` 資料夾，內容是 `upstream.json` 固定的 Skill 檔案。整合測試也會在暫存專案中安裝、修改並更新 Skill。
```

- [ ] **Step 5: 更新 README.ja.md**

日文與韓文的 Windows 顯示英文介面，所以介面文字以英文標示（與第 1 期相同）。

1. 在 `## セキュリティ上の注意` 標題之前加入：

````markdown
### GPUtw Skill

パッケージには、`upstream.json` で固定したリリースの GPUtw 公式 Skill が含まれており、AI アシスタントに GPUtw の使い方を教えます。GPUtw MCP Manager の **Skill** タブで **Install in folder…** を選ぶか、PowerShell から次のように実行してプロジェクトに導入します。

```powershell
.\gputw-mcp-cli.exe skill install C:\work\my-project
.\gputw-mcp-cli.exe skill status
.\gputw-mcp-cli.exe skill update --all
```

| AI ツール | プロジェクト内の場所 |
| --- | --- |
| Claude Code | `.claude\skills\gputw\`。`commands\gputw-*.md` は `.claude\commands\` にもコピーします |
| Codex、Gemini CLI | `.agents\skills\gputw\`（両方で 1 つを共有） |

`--agent claude,codex,gemini` で対象の AI ツールを選べます。既定では 3 つすべてです。各コピーには導入したファイルを記録する `.gputw-skill.json` があるため、コピーを Git にコミットすれば、チームメンバーも同じ方法で更新できます。更新では変更していないファイルだけを置き換えます。ローカルの変更は残し、削除したファイルは戻さず、自分で追加したファイルには触れません。`skill diff` でパッケージ内の版との差分を確認でき、`--force <ファイル>` または `--force-all` を付けた場合だけ上書きします。`skill pin` で固定したプロジェクトは `skill update --all` の対象外になります。`.gputw-skill.json` のないフォルダー（自分で clone した Skill など）は変更しません。新しい Skill を使うには、新しいパッケージに入れ替えてください。
````

2. 在「セキュリティ上の注意」清單最後加入：

```markdown
- Skill の導入では、選んだプロジェクト内の `.claude\skills\gputw\`、`.claude\commands\gputw-*.md`、`.agents\skills\gputw\` にだけ書き込みます。シンボリックリンクとジャンクションは拒否し、パッケージ内の各 Skill ファイルを `upstream.json` で固定した SHA-256 と照合します。
```

3. 在 `## コントリビュート` 標題之前加入：

```markdown
パッケージには、`upstream.json` で固定した Skill ファイルを収めた `skill\` フォルダーも含まれます。統合テストでは、一時プロジェクトへの Skill の導入、変更、更新も確認します。
```

- [ ] **Step 6: 更新 README.ko.md**

1. 在 `## 보안 참고 사항` 標題之前加入：

````markdown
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

`--agent claude,codex,gemini`로 AI 도구를 고를 수 있으며 기본값은 세 가지 모두입니다. 각 사본에는 설치한 파일을 기록하는 `.gputw-skill.json`이 있으므로 사본을 Git에 커밋하면 팀원도 같은 방법으로 업데이트할 수 있습니다. 업데이트는 변경하지 않은 파일만 교체합니다. 로컬 변경은 유지하고, 삭제한 파일은 되살리지 않으며, 직접 추가한 파일은 건드리지 않습니다. `skill diff`로 패키지 버전과의 차이를 확인할 수 있고, `--force <파일>` 또는 `--force-all`을 붙일 때만 덮어씁니다. `skill pin`으로 고정한 프로젝트는 `skill update --all`에서 제외됩니다. `.gputw-skill.json`이 없는 폴더(직접 clone한 Skill 등)는 변경하지 않습니다. 새 Skill을 사용하려면 새 패키지로 교체하세요.
````

2. 在「보안 참고 사항」清單最後加入：

```markdown
- Skill 설치는 선택한 프로젝트 안의 `.claude\skills\gputw\`, `.claude\commands\gputw-*.md`, `.agents\skills\gputw\`에만 씁니다. 심볼릭 링크와 정션은 거부하며, 패키지의 각 Skill 파일을 `upstream.json`에 고정된 SHA-256과 대조합니다.
```

3. 在 `## 기여하기` 標題之前加入：

```markdown
패키지에는 `upstream.json`에 고정된 Skill 파일이 담긴 `skill\` 폴더도 들어 있습니다. 통합 테스트는 임시 프로젝트에서 Skill 설치, 수정, 업데이트도 확인합니다.
```

- [ ] **Step 7: 最終檢查並 commit**

```powershell
cargo +1.91.0 fmt --manifest-path tray/Cargo.toml --all -- --check
cargo +1.91.0 test --locked --manifest-path tray/Cargo.toml
cargo +1.91.0 clippy --locked --manifest-path tray/Cargo.toml --all-targets -- -D warnings
python -m unittest discover -s tests -v
git status --short
```

Expected：三個 cargo 指令通過；Python 測試全部 PASS（第 1 期的 5 個加上 `SkillInstallTests` 2 個）；`git status` 只列出本任務修改的檔案，`Cargo.lock` 沒有變動。

```powershell
git add tests/test_portable.py README.md README.zh-TW.md README.ja.md README.ko.md
git commit -m "Test Skill installation and document it" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

## 規格對照

| 規格 | 任務 |
| --- | --- |
| 1 第 3 期範圍（CLI、Skill 分頁、打包；不做 Skill 移除指令） | Task 1-9 |
| 2.4 `skill-projects.json`、暫存檔再改名、測試群組子資料夾 | Task 4（沿用第 1 期 `DataDir`） |
| 5.1 固定 commit、雜湊記在 `upstream.json` 並由 `update-upstream.ps1` 產生、只收錄 `SKILL.md`／`guides/`／`references/`／`scripts/`／`commands/`／授權檔、換套件取得新版 | Task 1、2 |
| 5.2 安裝位置、`commands/gputw-*.md` 另外複製、Codex 與 Gemini 共用、預設全選 | Task 2、6、7、8 |
| 5.3 標記檔內容、沒有標記檔不碰、目的地已存在時拒絕、逐檔更新表格、`--force`／`--force-all`、新舊混雜時標示、標記檔只在成功後改寫 | Task 3、6、7、8 |
| 5.4 專案清單只在本機、標記檔可提交（內容雜湊忽略 CRLF／LF 差異、較舊的套件不會把較新的副本降版）、釘選略過 `--all` 且不標示可更新、清單失效項目靜默移除 | Task 3、4、6、7、8 |
| 5.5 `skill install／update／status／diff／pin／unpin／list` | Task 7 |
| 5.6 Skill 分頁的欄位與按鈕 | Task 8 |
| 6 只寫入 5.2 位置、拒絕符號連結與 junction、路徑在專案之內、DLL 只從 System32 | Task 1、2、4、6、8 |
| 8 單元測試（Skill 逐檔更新的每一種情況）與整合測試（Skill 安裝與更新） | Task 3、6、7、9 |
