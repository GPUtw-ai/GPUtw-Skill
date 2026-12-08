[CmdletBinding()]
param([switch]$SkipBuild)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$repo = $PSScriptRoot
$cache = Join-Path $repo '.npm-cache/portable-sources'
$dist = Join-Path $repo 'dist'
$package = Join-Path $dist 'GPUtw-MCP'
$manifest = Join-Path $repo 'tray/Cargo.toml'
$launcher = Join-Path $repo 'tray/target/release/gputw-mcp.exe'
$upstreamRoot = Join-Path $repo 'node_modules/@gputw/mcp-server'
$nodeVersion = '22.23.5'
$mcpVersion = '1.2.0'
$nodeUrl = "https://nodejs.org/dist/v$nodeVersion/win-x64/node.exe"
$gputwCommit = '56d14a4102264d3906cb0d70b99b34b453a349a8'
$gputwUrl = "https://raw.githubusercontent.com/GPUtw-ai/GPUtw-Skill/$gputwCommit/LICENSE"
New-Item -ItemType Directory -Force -Path $cache | Out-Null

function Test-FileHash($File, $Sha256) {
    return (Test-Path -LiteralPath $File -PathType Leaf) -and
        (Get-FileHash -LiteralPath $File -Algorithm SHA256).Hash -eq $Sha256
}

function Get-VerifiedDownload($Url, $Name, $Sha256) {
    $file = Join-Path $cache $Name
    if (Test-FileHash $file $Sha256) { return $file }

    $part = "$file.download"
    try {
        Invoke-WebRequest -UseBasicParsing -Uri $Url -OutFile $part
        if (-not (Test-FileHash $part $Sha256)) { throw "SHA-256 did not match for $Url" }
        Move-Item -LiteralPath $part -Destination $file -Force
    } finally {
        if (Test-Path -LiteralPath $part) { Remove-Item -LiteralPath $part }
    }
    return $file
}

function Get-NpmLicense($Url, $Name, $Sha256) {
    $archive = Get-VerifiedDownload $Url "$Name.tgz" $Sha256
    $license = & tar.exe -xOf $archive 'package/LICENSE'
    if ($LASTEXITCODE -ne 0 -or -not $license) { throw "Could not read $Name license." }
    $file = Join-Path $cache "$Name-LICENSE"
    Set-Content -LiteralPath $file -Value $license -Encoding UTF8
    return $file
}

Push-Location $repo
try {
    $server = Join-Path $upstreamRoot 'dist/stdio.mjs'
    $serverHash = 'B4A41F0B4A4F65359E98D36FB3A30492979CB1FE346EAAAB7E9AD6E34F1A4495'
    if (-not (Test-FileHash $server $serverHash)) {
        & npm.cmd ci --ignore-scripts --no-audit --no-fund --cache .npm-cache
        if ($LASTEXITCODE -ne 0) { throw 'npm dependency restore failed.' }
        if (-not (Test-FileHash $server $serverHash)) { throw 'Official GPUtw bundle SHA-256 did not match.' }
    }

    if (-not $SkipBuild) {
        & cargo build --locked --release --manifest-path $manifest
        if ($LASTEXITCODE -ne 0) { throw 'Rust build failed.' }
    }
    if (-not (Test-Path -LiteralPath $launcher -PathType Leaf)) { throw "Missing launcher at $launcher" }

    $node = Get-VerifiedDownload $nodeUrl 'node.exe' '247E9693D316DA9857E44990E5E11709F596F18112251B8026EC6EED80BDF38A'
    $nodeLicense = Get-VerifiedDownload "https://raw.githubusercontent.com/nodejs/node/v$nodeVersion/LICENSE" 'LICENSE' 'C738AE413CF561F174E34F6961F8CA458AAE2369A73640DDA6234C629B98BCC4'
    $gputwLicense = Get-VerifiedDownload $gputwUrl 'GPUtw-LICENSE' '1B359D2AC13BA7EAD7926DB0A74573BE24F5BFDB89A6DDCB4D4336813442BE1B'

    $files = [ordered]@{
        'gputw-mcp.exe' = $launcher
        'README.md' = (Join-Path $repo 'README.md')
        'runtime/node.exe' = $node
        'runtime/stdio.mjs' = $server
        "licenses/Node.js-$nodeVersion-LICENSE" = $nodeLicense
        "licenses/GPUtw-MCP-$mcpVersion-LICENSE" = $gputwLicense
        'licenses/npm/modelcontextprotocol-sdk-1.30.0-LICENSE' = (Get-NpmLicense 'https://registry.npmjs.org/@modelcontextprotocol/sdk/-/sdk-1.30.0.tgz' 'sdk-1.30.0' '2CAC3F3E38FEC2815ED9EFAFA2947FAF8C6957310684F99703F3D180F3E9AF1A')
        'licenses/npm/fast-uri-3.1.8-LICENSE' = (Get-NpmLicense 'https://registry.npmjs.org/fast-uri/-/fast-uri-3.1.8.tgz' 'fast-uri-3.1.8' '86BE033B406A7737C0521EDC8FE3E15C7AC0CB6B5E509478CC9539A2EFAA086C')
    }
    # Match versions embedded in the official server's bundle, not semver ranges.
    $npmLicenses = [ordered]@{
        ajv = '8.20.0'
        'ajv-formats' = '3.0.1'
        'fast-deep-equal' = '3.1.3'
        'json-schema-traverse' = '1.0.0'
        zod = '3.25.76'
        'zod-to-json-schema' = '3.25.2'
    }
    foreach ($name in $npmLicenses.Keys) {
        $source = Join-Path $repo "node_modules/$name"
        $version = (Get-Content -Raw -LiteralPath (Join-Path $source 'package.json') | ConvertFrom-Json).version
        if ($version -ne $npmLicenses[$name]) { throw "License input requires $name $($npmLicenses[$name])." }
        $files["licenses/npm/$name-$version-LICENSE"] = Join-Path $source 'LICENSE'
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
                if (-not (Test-FileHash $target (Get-FileHash -LiteralPath $source).Hash)) {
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
    Get-FileHash -LiteralPath $zip
} finally {
    Pop-Location
}
