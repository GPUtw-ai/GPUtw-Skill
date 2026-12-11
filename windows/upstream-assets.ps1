# Shared by the Windows packager and the upstream release reviewer.

function Test-AssetHash($File, $Hash, $Algorithm = 'SHA256') {
    return (Test-Path -LiteralPath $File -PathType Leaf) -and
        (Get-FileHash -LiteralPath $File -Algorithm $Algorithm).Hash -eq $Hash
}

function Get-OfficialAsset($Cache, $Url, $Name, $Hash, $Algorithm = 'SHA256') {
    New-Item -ItemType Directory -Force -Path $Cache | Out-Null
    $file = Join-Path $Cache $Name
    if ($Hash -and (Test-AssetHash $file $Hash $Algorithm)) { return $file }

    $pending = "$file.$([guid]::NewGuid().ToString('N')).download"
    try {
        Invoke-WebRequest -Uri $Url -OutFile $pending
        if ($Hash -and -not (Test-AssetHash $pending $Hash $Algorithm)) {
            throw "Invalid $Algorithm hash for $Url"
        }
        Move-Item -LiteralPath $pending -Destination $file -Force
    } finally {
        if (Test-Path -LiteralPath $pending) { Remove-Item -LiteralPath $pending }
    }
    return $file
}

function Get-OfficialNpmTarball($Cache, $Name, $Version, $Integrity) {
    if ($Name -cnotmatch '^(?:@[a-z0-9_.-]+/)?[a-z0-9_.-]+$' -or
        $Version -cnotmatch '^\d+\.\d+\.\d+(?:-[0-9a-zA-Z.-]+)?$' -or
        $Integrity -cnotmatch '^sha512-[A-Za-z0-9+/]{86}==$') {
        throw "Invalid pinned npm metadata for $Name@$Version."
    }
    $digest = [Convert]::ToHexString([Convert]::FromBase64String($Integrity.Substring(7)))
    $leaf = $Name.Split('/')[-1]
    $identifier = $Name.Replace('/', '-')
    Get-OfficialAsset $Cache "https://registry.npmjs.org/$Name/-/$leaf-$Version.tgz" "$identifier-$Version.tgz" $digest 'SHA512'
}

function Export-NpmEntry($Archive, $Entry, $Destination) {
    $info = [Diagnostics.ProcessStartInfo]::new('tar.exe')
    $info.RedirectStandardOutput = $true
    $info.UseShellExecute = $false
    foreach ($argument in '-xOf', $Archive, "package/$Entry") {
        $info.ArgumentList.Add($argument)
    }
    $pending = "$Destination.$([guid]::NewGuid().ToString('N')).download"
    try {
        $process = [Diagnostics.Process]::Start($info)
        try {
            $output = [IO.File]::Create($pending)
            try { $process.StandardOutput.BaseStream.CopyTo($output) }
            finally { $output.Dispose() }
            $process.WaitForExit()
            if ($process.ExitCode -ne 0 -or -not (Get-Item -LiteralPath $pending).Length) {
                throw "Could not extract package/$Entry from $Archive."
            }
        } finally {
            $process.Dispose()
        }
        Move-Item -LiteralPath $pending -Destination $Destination -Force
    } finally {
        if (Test-Path -LiteralPath $pending) { Remove-Item -LiteralPath $pending }
    }
    return $Destination
}

function Get-NpmNoticeFiles($Archive) {
    $paths = & tar.exe -tf $Archive
    if ($LASTEXITCODE -ne 0) { throw "Could not list $Archive." }
    $paths | Where-Object { $_ -imatch '^package/(?:licen[cs]e|notice|copying|copyright)[a-z0-9_.-]*$' } |
        ForEach-Object { $_.Substring(8) } | Sort-Object -Unique
}

function Get-ApprovedNoticePaths($Archive, $Notice) {
    $available = @(Get-NpmNoticeFiles $Archive)
    foreach ($filename in @($Notice.files)) {
        if ($filename -cnotin $available) {
            throw "Missing reviewed notice $filename for $($Notice.name)@$($Notice.version)."
        }
        $filename
    }
}

function Get-OfficialMcpSourceBase($Commit) {
    if ($Commit -cnotmatch '^[0-9a-f]{40}$') { throw "Invalid upstream commit $Commit." }
    return "https://raw.githubusercontent.com/GPUtw-ai/GPUtw-Skill/$Commit"
}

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
