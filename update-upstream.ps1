[CmdletBinding(DefaultParameterSetName = 'Preview')]
param(
    [Parameter(Mandatory, ParameterSetName = 'Preview')]
    [ValidatePattern('^v\d+\.\d+\.\d+$')]
    [string]$RepoTag,
    [Parameter(Mandatory, ParameterSetName = 'Preview')]
    [ValidatePattern('^\d+\.\d+\.\d+$')]
    [string]$McpVersion,
    [Parameter(Mandatory, ParameterSetName = 'Apply')]
    [string]$ReviewedManifest
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'upstream-assets.ps1')

$manifestPath = Join-Path $PSScriptRoot 'upstream.json'
$current = Get-Content -Raw -LiteralPath $manifestPath | ConvertFrom-Json -AsHashtable
$assetCache = Join-Path $PSScriptRoot '.npm-cache/portable-sources'
$previewRoot = Join-Path $PSScriptRoot '.npm-cache/upstream-preview'

function Read-OfficialRelease($Tag, $Version) {
    if ($Tag -cnotmatch '^v\d+\.\d+\.\d+$' -or $Version -cnotmatch '^\d+\.\d+\.\d+$') {
        throw 'An exact stable Git tag and exact stable npm version are required.'
    }

    $github = 'https://api.github.com/repos/GPUtw-ai/GPUtw-Skill'
    $release = Invoke-RestMethod -Uri "$github/releases/tags/$Tag" -UserAgent 'GPUtw-MCP-Windows-Packager' -TimeoutSec 30
    if ($release.tag_name -cne $Tag -or $release.draft -or $release.prerelease) {
        throw "The official GPUtw repository does not identify $Tag as a stable release."
    }
    $repoCommit = (Invoke-RestMethod -Uri "$github/commits/$Tag" -UserAgent 'GPUtw-MCP-Windows-Packager' -TimeoutSec 30).sha
    $npmUri = "https://registry.npmjs.org/@gputw%2fmcp-server/$Version"
    $npmRelease = Invoke-RestMethod -Uri $npmUri -TimeoutSec 30
    if ($npmRelease.name -cne '@gputw/mcp-server' -or $npmRelease.version -cne $Version) {
        throw "The npm registry did not identify GPUtw MCP $Version."
    }
    $gitHead = $npmRelease.gitHead
    $source = Get-OfficialMcpSourceBase $gitHead
    $publishedCommit = (Invoke-RestMethod -Uri "$github/commits/$gitHead" -UserAgent 'GPUtw-MCP-Windows-Packager' -TimeoutSec 30).sha
    if ($publishedCommit -cne $gitHead) { throw "npm gitHead $gitHead is missing from the official GPUtw repository." }

    $stage = Join-Path $previewRoot "$Tag-$Version-$([guid]::NewGuid().ToString('N'))"
    $null = Get-OfficialAsset $stage "$source/LICENSE" 'GPUtw-LICENSE'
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
    $sourcePackage = Invoke-RestMethod -Uri "$source/mcp/package.json" -TimeoutSec 30
    if ($sourcePackage -is [string]) { $sourcePackage = $sourcePackage | ConvertFrom-Json }
    if ($sourcePackage.name -cne '@gputw/mcp-server' -or $sourcePackage.version -cne $Version) {
        throw "GPUtw mcp/package.json at npm gitHead does not identify version $Version."
    }

    $archive = Get-OfficialNpmTarball $assetCache '@gputw/mcp-server' $Version $npmRelease.dist.integrity
    $bundle = Export-NpmEntry $archive 'dist/stdio.mjs' (Join-Path $stage 'stdio.mjs')
    $npmManifestPath = Export-NpmEntry $archive 'package.json' (Join-Path $stage 'GPUtw-npm-package.json')
    $npmManifest = Get-Content -Raw -LiteralPath $npmManifestPath | ConvertFrom-Json
    if ($npmManifest.name -cne '@gputw/mcp-server' -or $npmManifest.version -cne $Version) {
        throw "The official npm archive does not identify itself as GPUtw MCP $Version."
    }

    $lock = (Get-Content -Raw -LiteralPath $packageLock | ConvertFrom-Json -AsHashtable).packages
    $bundleLines = Get-Content -LiteralPath $bundle
    $references = @(
        $bundleLines | ForEach-Object {
            if ($_ -match '^// (?<path>(?:node_modules/(?<name>(?:@[^/]+/)?[^/]+)/)+)') {
                [pscustomobject]@{ name = $Matches.name; path = $Matches.path.TrimEnd('/') }
            }
        } | Sort-Object path -Unique
    )
    if ($references.Count -eq 0) { throw 'No embedded dependency paths were recovered. Inspect the upstream bundle format.' }
    $notices = foreach ($reference in $references) {
        $dependency = $lock[$reference.path]
        if (-not $dependency -or -not $dependency.version -or -not $dependency.integrity) {
            throw "The npm source lockfile does not pin bundled path $($reference.path). Review upstream build inputs."
        }
        $depArchive = Get-OfficialNpmTarball $assetCache $reference.name $dependency.version $dependency.integrity
        $files = @(Get-NpmNoticeFiles $depArchive)
        if (-not $files.Count) { Write-Warning "Review notices for $($reference.name)@$($dependency.version)." }
        [ordered]@{
            name = $reference.name
            version = $dependency.version
            integrity = $dependency.integrity
            files = $files
        }
    }
    $candidate = [ordered]@{
        repoTag = $Tag
        repoCommit = $repoCommit
        mcpVersion = $Version
        gitHead = $gitHead
        npmIntegrity = $npmRelease.dist.integrity
        bundleSha256 = (Get-FileHash -LiteralPath $bundle).Hash
        licenseSha256 = (Get-FileHash -LiteralPath (Join-Path $stage 'GPUtw-LICENSE')).Hash
        bundledNotices = @($notices | Sort-Object { $_.name }, { $_.version } -Unique)
        node = $current.node
        skill = [ordered]@{
            version = $Tag.Substring(1)
            commit = $repoCommit
            files = @($skillFiles | Sort-Object { $_.path } -CaseSensitive)
        }
    }

    return @{
        directory = $stage
        candidate = $candidate
        lock = $lock
        imports = @($bundleLines | Where-Object { $_ -cmatch '^(?:import|export) ' })
    }
}

if ($PSCmdlet.ParameterSetName -eq 'Preview') {
    $release = Read-OfficialRelease $RepoTag $McpVersion
    $candidatePath = Join-Path $release.directory 'candidate-upstream.json'
    $release.candidate | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath $candidatePath -Encoding utf8NoBOM
    $release.imports | Set-Content -LiteralPath (Join-Path $release.directory 'bundle-imports.txt') -Encoding utf8NoBOM
    "Prepared $candidatePath"
    'Review the bundle imports and embedded dependency inventory against the official build sources before applying this manifest.'
    return
}

$reviewedPath = (Resolve-Path -LiteralPath $ReviewedManifest).ProviderPath
$reviewed = Get-Content -Raw -LiteralPath $reviewedPath | ConvertFrom-Json -AsHashtable
$release = Read-OfficialRelease $reviewed.repoTag $reviewed.mcpVersion
foreach ($field in 'repoCommit', 'gitHead', 'npmIntegrity', 'bundleSha256', 'licenseSha256') {
    if ($reviewed[$field] -cne $release.candidate[$field]) {
        throw "The reviewed $field does not match the official GPUtw release."
    }
}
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
foreach ($notice in $reviewed.bundledNotices) {
    $key = "$($notice.name)@$($notice.version)"
    if ($reviewedKeys.ContainsKey($key) -or -not $notice.files.Count) {
        throw "Duplicate or missing reviewed notices for $key."
    }
    $reviewedKeys[$key] = $notice
    $namePattern = '/'+[regex]::Escape($notice.name)+'$'
    $matchedPin = $release.lock.GetEnumerator() | Where-Object {
        $_.Key -cmatch $namePattern -and $_.Value.version -ceq $notice.version -and
        $_.Value.integrity -ceq $notice.integrity
    }
    if (-not $matchedPin) { throw "The npm source lockfile does not confirm $key with that integrity." }
    $archive = Get-OfficialNpmTarball $assetCache $notice.name $notice.version $notice.integrity
    $null = Get-ApprovedNoticePaths $archive $notice
}
foreach ($notice in $release.candidate.bundledNotices) {
    $key = "$($notice.name)@$($notice.version)"
    if (-not $reviewedKeys.ContainsKey($key) -or @($notice.files | Where-Object { $_ -cnotin $reviewedKeys[$key].files }).Count) {
        throw "The reviewed manifest omits bundled license files for $key."
    }
}

$release.candidate.bundledNotices = $reviewed.bundledNotices
$pending = "$manifestPath.$([guid]::NewGuid().ToString('N')).download"
try {
    $release.candidate | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath $pending -Encoding utf8NoBOM
    Move-Item -LiteralPath $pending -Destination $manifestPath -Force
} finally {
    if (Test-Path -LiteralPath $pending) { Remove-Item -LiteralPath $pending }
}
"Updated upstream.json to GPUtw MCP $($reviewed.mcpVersion) ($($reviewed.repoTag)). Rebuild the portable package to use it."
