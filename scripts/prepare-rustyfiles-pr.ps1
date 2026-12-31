#Requires -Version 7.0
<#
.SYNOPSIS
    Prepares the rustyfiles add-on update for an Obriva release.

.DESCRIPTION
    Checks the zip against SHA256SUMS.txt, uploads the zip and obriva.exe to
    VirusTotal, updates only the Obriva entry from gelenmedya/rustyfiles main,
    and pushes branch obriva-X.Y.Z to the fork. Does not open a pull request.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$Version,

    [Parameter(Mandatory = $true)]
    [string]$ZipPath,

    [Parameter(Mandatory = $true)]
    [string]$ExePath,

    [Parameter(Mandatory = $true)]
    [string]$SumsPath,

    [string]$AddonsPath,

    [string]$UpstreamRepository = "gelenmedya/rustyfiles",

    [string]$ForkRepository = "ItsJhonAlex/rustyfiles",

    [string]$WorkDir,

    [switch]$SkipVirusTotal,

    [switch]$SkipFork
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

function Get-Sha256([string]$Path) {
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Read-ExpectedZipHash([string]$Path) {
    $line = (Get-Content -LiteralPath $Path -Encoding ascii | Select-Object -First 1).Trim()
    if ($line -notmatch '^([0-9a-f]{64})  obriva-windows-x64\.zip$') {
        throw "SHA256SUMS.txt does not contain a hash for obriva-windows-x64.zip."
    }
    return $Matches[1]
}

function Get-VirusTotalGuiUrl([string]$Sha256) {
    return "https://www.virustotal.com/gui/file/$Sha256"
}

function Read-VirusTotalJson([string]$Raw, [string]$Action) {
    if ([string]::IsNullOrWhiteSpace($Raw)) {
        throw "VirusTotal returned an empty response while trying to $Action."
    }
    try {
        $parsed = $Raw | ConvertFrom-Json
    } catch {
        throw "VirusTotal returned a non-JSON response while trying to ${Action}: $Raw"
    }
    if ($parsed.PSObject.Properties.Name -contains "error") {
        $message = $parsed.error.message
        if ([string]::IsNullOrWhiteSpace($message)) {
            $message = $Raw
        }
        throw "VirusTotal rejected the attempt to ${Action}: $message"
    }
    return $parsed
}

function Invoke-VirusTotalUpload([string]$Path, [string]$ApiKey) {
    $size = (Get-Item -LiteralPath $Path).Length
    $endpoint = "https://www.virustotal.com/api/v3/files"
    if ($size -gt 32MB) {
        $upload = curl.exe -sS -H "x-apikey: $ApiKey" -H "accept: application/json" `
            "https://www.virustotal.com/api/v3/files/upload_url"
        if ($LASTEXITCODE -ne 0) {
            throw "VirusTotal did not return an upload URL for $Path."
        }
        $parsedUpload = Read-VirusTotalJson -Raw $upload -Action "get an upload URL for $Path"
        if (-not ($parsedUpload.PSObject.Properties.Name -contains "data") -or -not $parsedUpload.data) {
            throw "VirusTotal returned an empty upload URL for $Path."
        }
        $endpoint = $parsedUpload.data
    }

    $response = curl.exe -sS -X POST $endpoint `
        -H "x-apikey: $ApiKey" `
        -H "accept: application/json" `
        -F "file=@$Path"
    if ($LASTEXITCODE -ne 0) {
        throw "VirusTotal upload failed for $Path."
    }
    $parsed = Read-VirusTotalJson -Raw $response -Action "upload $Path"
    if (-not ($parsed.PSObject.Properties.Name -contains "data") -or -not $parsed.data.id) {
        throw "VirusTotal rejected the upload of $Path."
    }
}

function Update-JsonField {
    param(
        [string]$Text,
        [string]$Pattern,
        [string]$Replacement,
        [string]$Field
    )

    $found = [regex]::Matches($Text, $Pattern)
    if ($found.Count -ne 1) {
        throw "Expected one $Field field in the obriva entry, found $($found.Count)."
    }
    return [regex]::Replace($Text, $Pattern, $Replacement, 1)
}

function Update-ObrivaAddonsEntry {
    param(
        [string]$Json,
        [string]$Version,
        [string]$Sha256,
        [long]$Size
    )

    $idMatch = [regex]::Match($Json, '"id"\s*:\s*"obriva"')
    if (-not $idMatch.Success) {
        throw "addons.json has no obriva entry."
    }

    $searchFrom = $idMatch.Index + $idMatch.Length
    $nextId = [regex]::Match($Json.Substring($searchFrom), '"id"\s*:\s*"')
    $end = if ($nextId.Success) { $searchFrom + $nextId.Index } else { $Json.Length }
    $entry = $Json.Substring($idMatch.Index, $end - $idMatch.Index)

    $zipUrl = "https://github.com/ItsJhonAlex/Obriva/releases/download/v$Version/obriva-windows-x64.zip"
    $iconUrl = "https://github.com/ItsJhonAlex/Obriva/releases/download/v$Version/obriva.png"

    $updated = $entry
    $updated = Update-JsonField $updated '("version"\s*:\s*")[^"]*(")' ('${1}' + $Version + '${2}') "version"
    $updated = Update-JsonField $updated '("url"\s*:\s*")[^"]*(")' ('${1}' + $zipUrl + '${2}') "url"
    $updated = Update-JsonField $updated '("sha256"\s*:\s*")[^"]*(")' ('${1}' + $Sha256 + '${2}') "sha256"
    $updated = Update-JsonField $updated '("size"\s*:\s*)\d+' ('${1}' + $Size) "size"
    $updated = Update-JsonField $updated '("icon"\s*:\s*")[^"]*(")' ('${1}' + $iconUrl + '${2}') "icon"

    $result = $Json.Substring(0, $idMatch.Index) + $updated + $Json.Substring($end)
    try {
        $null = $result | ConvertFrom-Json
    } catch {
        throw "Updated addons.json is not valid JSON."
    }
    return $result
}

function Write-ReleaseSummary {
    param(
        [string]$Version,
        [string]$Sha256,
        [long]$Size,
        [string]$ZipUrl,
        [string]$ExeUrl,
        [string]$Branch
    )

    $title = "Obriva in the add-on list is $Version"
    $body = @"
$title

- Release: https://github.com/ItsJhonAlex/Obriva/releases/tag/v$Version
- SHA-256: ``$Sha256``
- Size (bytes): $Size
- VirusTotal zip: $ZipUrl
- VirusTotal exe: $ExeUrl
- Fork branch: ``$Branch``

Open the pull request from that branch when ready. Do not merge from this job.
"@

    Write-Host $body
    if ($env:GITHUB_STEP_SUMMARY) {
        Add-Content -Path $env:GITHUB_STEP_SUMMARY -Value $body -Encoding utf8
    }
}

if ($Version -notmatch '^\d+\.\d+\.\d+$') {
    throw "Version must look like X.Y.Z."
}
if (-not (Test-Path -LiteralPath $ZipPath)) { throw "Missing zip: $ZipPath" }
if (-not (Test-Path -LiteralPath $ExePath)) { throw "Missing exe: $ExePath" }
if (-not (Test-Path -LiteralPath $SumsPath)) { throw "Missing SHA256SUMS.txt: $SumsPath" }

$zipHash = Get-Sha256 $ZipPath
$exeHash = Get-Sha256 $ExePath
$expected = Read-ExpectedZipHash $SumsPath
if ($zipHash -ne $expected) {
    throw "SHA256SUMS.txt hash $expected does not match the zip hash $zipHash."
}
$zipSize = (Get-Item -LiteralPath $ZipPath).Length
$zipVt = Get-VirusTotalGuiUrl $zipHash
$exeVt = Get-VirusTotalGuiUrl $exeHash
$branch = "obriva-$Version"

if (-not $SkipVirusTotal) {
    $apiKey = $env:VIRUSTOTAL_API_KEY
    if ([string]::IsNullOrWhiteSpace($apiKey)) {
        throw "VIRUSTOTAL_API_KEY is missing."
    }
    Invoke-VirusTotalUpload -Path $ZipPath -ApiKey $apiKey
    Invoke-VirusTotalUpload -Path $ExePath -ApiKey $apiKey
}

if ($SkipFork) {
    if ([string]::IsNullOrWhiteSpace($AddonsPath)) {
        throw "AddonsPath is required when SkipFork is set."
    }
} else {
    $token = $env:RUSTYFILES_FORK_TOKEN
    if ([string]::IsNullOrWhiteSpace($token)) {
        throw "RUSTYFILES_FORK_TOKEN is missing."
    }
    if ([string]::IsNullOrWhiteSpace($WorkDir)) {
        $WorkDir = Join-Path ([System.IO.Path]::GetTempPath()) "rustyfiles-obriva-$Version"
    }
    if (Test-Path -LiteralPath $WorkDir) {
        Remove-Item -LiteralPath $WorkDir -Recurse -Force
    }

    git clone --branch main --single-branch "https://github.com/$UpstreamRepository.git" $WorkDir
    if ($LASTEXITCODE -ne 0) { throw "Could not clone $UpstreamRepository." }

    Push-Location $WorkDir
    try {
        git remote add fork "https://github.com/$ForkRepository.git"
        if ($LASTEXITCODE -ne 0) { throw "Could not add the fork remote." }
        $existing = git -c "http.extraheader=AUTHORIZATION: bearer $token" ls-remote --heads fork $branch
        if ($LASTEXITCODE -ne 0) { throw "Could not list branches on $ForkRepository." }
        if ($existing) {
            throw "Branch $branch already exists on $ForkRepository."
        }
        git checkout -b $branch
        if ($LASTEXITCODE -ne 0) { throw "Could not create branch $branch." }
        $AddonsPath = Join-Path $WorkDir "addons.json"
    } finally {
        Pop-Location
    }
}

if (-not (Test-Path -LiteralPath $AddonsPath)) {
    throw "Missing addons.json: $AddonsPath"
}

$original = [System.IO.File]::ReadAllText($AddonsPath)
$updated = Update-ObrivaAddonsEntry -Json $original -Version $Version -Sha256 $zipHash -Size $zipSize
$utf8 = [System.Text.UTF8Encoding]::new($false)
[System.IO.File]::WriteAllText($AddonsPath, $updated, $utf8)

if (-not $SkipFork) {
    Push-Location $WorkDir
    try {
        git add addons.json
        git -c user.name="github-actions[bot]" -c user.email="41898282+github-actions[bot]@users.noreply.github.com" `
            commit -m "Update Obriva to $Version"
        if ($LASTEXITCODE -ne 0) { throw "Could not commit the Obriva add-on update." }
        git -c "http.extraheader=AUTHORIZATION: bearer $token" push -u fork $branch
        if ($LASTEXITCODE -ne 0) { throw "Could not push $branch to $ForkRepository." }
    } finally {
        Pop-Location
    }
}

Write-ReleaseSummary -Version $Version -Sha256 $zipHash -Size $zipSize -ZipUrl $zipVt -ExeUrl $exeVt -Branch $branch
