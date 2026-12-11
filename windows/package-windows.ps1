[CmdletBinding()]
param(
    [string]$OutputDirectory = 'dist',
    [switch]$SkipBuild,
    [switch]$VerifyUpstream
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$repo = $PSScriptRoot
. (Join-Path $repo 'upstream-assets.ps1')
$cache = Join-Path $repo '.npm-cache/portable-sources'
$dist = [IO.Path]::GetFullPath($OutputDirectory, $repo)
$package = Join-Path $dist 'GPUtw-MCP'
$manifest = Join-Path $repo 'tray/Cargo.toml'
$launcher = Join-Path $repo 'tray/target/release/gputw-mcp.exe'
$cli = Join-Path $repo 'tray/target/release/gputw-mcp-cli.exe'
$upstreamPath = Join-Path $repo 'upstream.json'
$upstream = Get-Content -Raw -LiteralPath $upstreamPath | ConvertFrom-Json -AsHashtable
$nodeVersion = $upstream.node.version
$mcpVersion = $upstream.mcpVersion
foreach ($hash in $upstream.bundleSha256, $upstream.licenseSha256, $upstream.node.sha256, $upstream.node.licenseSha256) {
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

Push-Location $repo
try {
    $gputwSource = Get-OfficialMcpSourceBase $upstream.gitHead
    $gputwTarball = Get-OfficialNpmTarball $cache '@gputw/mcp-server' $mcpVersion $upstream.npmIntegrity
    $server = Export-NpmEntry $gputwTarball 'dist/stdio.mjs' (Join-Path $cache "gputw-$mcpVersion-stdio.mjs")
    if (-not (Test-AssetHash $server $upstream.bundleSha256)) {
        throw 'Official GPUtw bundle SHA-256 did not match.'
    }
    if ($nodeVersion -cnotmatch '^\d+\.\d+\.\d+$') {
        throw "Invalid pinned Node.js version $nodeVersion."
    }
    $node = Get-OfficialAsset $cache "https://nodejs.org/dist/v$nodeVersion/win-x64/node.exe" 'node.exe' $upstream.node.sha256
    $nodeLicense = Get-OfficialAsset $cache "https://raw.githubusercontent.com/nodejs/node/v$nodeVersion/LICENSE" 'LICENSE' $upstream.node.licenseSha256
    $gputwLicense = Get-OfficialAsset $cache "$gputwSource/LICENSE" 'GPUtw-LICENSE' $upstream.licenseSha256

    $files = [ordered]@{
        'gputw-mcp.exe' = $launcher
        'gputw-mcp-cli.exe' = $cli
        'README.md' = (Join-Path $repo 'README.md')
        'LICENSE' = (Join-Path $repo 'LICENSE')
        'upstream.json' = $upstreamPath
        'runtime/node.exe' = $node
        'runtime/stdio.mjs' = $server
        "licenses/Node.js-$nodeVersion-LICENSE" = $nodeLicense
        "licenses/GPUtw-MCP-$mcpVersion-LICENSE" = $gputwLicense
    }
    foreach ($relative in 'README.zh-TW.md', 'README.ja.md', 'README.ko.md', 'assets/banner.png') {
        $files[$relative] = Join-Path $repo $relative
    }
    foreach ($notice in $upstream.bundledNotices) {
        $archive = Get-OfficialNpmTarball $cache $notice.name $notice.version $notice.integrity
        $identifier = "$($notice.name.TrimStart('@').Replace('/', '-'))-$($notice.version)"
        foreach ($filename in @(Get-ApprovedNoticePaths $archive $notice)) {
            $filenameInPackage = "$identifier-$filename"
            $files["licenses/npm/$filenameInPackage"] =
                Export-NpmEntry $archive $filename (Join-Path $cache $filenameInPackage)
        }
    }
    foreach ($file in $skill.files) {
        $files["skill/$($file.path)"] = Get-OfficialSkillFile $cache $skill.commit $file.path $file.sha256
    }
    if ($VerifyUpstream) {
        "Verified GPUtw MCP $mcpVersion ($($upstream.repoTag)), Node.js $nodeVersion, $($upstream.bundledNotices.Count) bundled license inventories, and $($skill.files.Count) Skill files."
        return
    }

    if (-not $SkipBuild) {
        & cargo build --locked --release --manifest-path $manifest
        if ($LASTEXITCODE -ne 0) { throw 'Rust build failed.' }
    }
    foreach ($binary in $launcher, $cli) {
        if (-not (Test-Path -LiteralPath $binary -PathType Leaf)) { throw "Missing launcher at $binary" }
        if ($SkipBuild -and (Get-Item -LiteralPath $binary).LastWriteTimeUtc -lt
            (Get-Item -LiteralPath $upstreamPath).LastWriteTimeUtc) {
            throw 'The launcher predates upstream.json. Rebuild before using -SkipBuild.'
        }
    }

    foreach ($relative in 'gputw-mcp.exe', 'gputw-mcp-cli.exe', 'runtime/node.exe') {
        $target = Join-Path $package $relative
        if ((Test-Path -LiteralPath $target -PathType Leaf) -and
            -not (Test-AssetHash $target (Get-FileHash -LiteralPath $files[$relative]).Hash)) {
            try { [IO.File]::Open($target, 'Open', 'Write', 'ReadWrite').Dispose() }
            catch { throw "Could not update $target. Close active GPUtw MCP connections or use -OutputDirectory." }
        }
    }

    $metadata = & cargo metadata --locked --offline --filter-platform x86_64-pc-windows-msvc --format-version 1 --manifest-path $manifest
    if ($LASTEXITCODE -ne 0) { throw 'Could not read Rust dependency licenses.' }
    foreach ($dependency in ($metadata | ConvertFrom-Json).packages) {
        if (-not $dependency.source) { continue }
        $directory = Split-Path -Parent $dependency.manifest_path
        $licenses = Get-ChildItem -LiteralPath $directory -File | Where-Object { $_.Name -match '^(LICENSE|COPYING|NOTICE)' }
        if (-not $licenses) { throw "Missing license for crate $($dependency.name)." }
        foreach ($license in $licenses) {
            $files["licenses/rust/$($dependency.name)-$($dependency.version)/$($license.Name)"] = $license.FullName
        }
    }
    $rustRoot = & rustc --print sysroot
    if ($LASTEXITCODE -ne 0) { throw 'Could not locate the Rust standard library notices.' }
    $rustDocs = Join-Path $rustRoot 'share/doc/rust'
    $rustNotice = Join-Path $rustDocs 'COPYRIGHT-library.html'
    if (Test-Path -LiteralPath $rustNotice -PathType Leaf) {
        $files['licenses/rust-standard-library/COPYRIGHT-library.html'] = $rustNotice
        foreach ($license in Get-ChildItem -LiteralPath (Join-Path $rustDocs 'licenses') -File) {
            $files["licenses/rust-standard-library/licenses/$($license.Name)"] = $license.FullName
        }
    }

    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = Join-Path $dist 'GPUtw-MCP-windows-x64.zip'
    $pending = "$zip.download"
    New-Item -ItemType Directory -Force -Path $package | Out-Null
    try {
        $archive = [System.IO.Compression.ZipFile]::Open($pending, 'Create')
        try {
            foreach ($relative in $files.Keys) {
                $source = $files[$relative]
                $target = Join-Path $package $relative
                New-Item -ItemType Directory -Force -Path (Split-Path -Parent $target) | Out-Null
                if (-not (Test-AssetHash $target (Get-FileHash -LiteralPath $source).Hash)) {
                    Copy-Item -LiteralPath $source -Destination $target -Force
                }
                [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
                    $archive, $source, "GPUtw-MCP/$relative", 'Optimal'
                ) | Out-Null
            }
        } finally {
            $archive.Dispose()
        }
        Move-Item -LiteralPath $pending -Destination $zip -Force
    } finally {
        if (Test-Path -LiteralPath $pending) { Remove-Item -LiteralPath $pending }
    }
    Get-Item -LiteralPath (Join-Path $package 'gputw-mcp.exe'), $zip | Select-Object FullName, Length
    "SHA-256 $((Get-FileHash -LiteralPath $zip).Hash)"
} finally {
    Pop-Location
}
