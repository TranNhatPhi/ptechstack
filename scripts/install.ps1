$ErrorActionPreference = "Stop"

$Repo = if ($env:PTECHSTACK_REPO) { $env:PTECHSTACK_REPO } else { "TranNhatPhi/ptechstack" }
$InstallDir = if ($env:PTECHSTACK_INSTALL_DIR) { $env:PTECHSTACK_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "Ptechstack\bin" }
$Artifact = "ptechstack-windows-x86_64.zip"

$Version = $env:PTECHSTACK_VERSION
if (-not $Version) {
    try {
        # Prefer redirect lookup on github.com to avoid api.github.com 60 req/hr unauthenticated rate limits.
        $resp = Invoke-WebRequest -Uri "https://github.com/$Repo/releases/latest" -UseBasicParsing -MaximumRedirection 0 -ErrorAction SilentlyContinue
        $loc = $resp.Headers.Location
        if ($loc -and $loc -match '/tag/([^/\s]+)$') {
            $Version = $Matches[1]
        }
    } catch {
        if ($_.Exception.Response -and $_.Exception.Response.Headers) {
            $loc = $_.Exception.Response.Headers["Location"]
            if ($loc -and $loc -match '/tag/([^/\s]+)$') {
                $Version = $Matches[1]
            }
        }
    }
}
if (-not $Version) {
    try {
        $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ "User-Agent" = "ptechstack-installer" }
        $Version = $release.tag_name
    } catch {
        throw "Could not resolve latest GitHub Release for $Repo ($($_.Exception.Message)). You can pin a version directly: `$env:PTECHSTACK_VERSION='v0.6.0'; irm https://raw.githubusercontent.com/$Repo/main/scripts/install.ps1 | iex"
    }
}

if (-not $Version) {
    throw "Could not determine latest release tag for $Repo. Ensure a release (e.g. v0.3.0) is published."
}

$BaseUrl = "https://github.com/$Repo/releases/download/$Version"
$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("ptechstack-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $TempDir | Out-Null

try {
    $ZipPath = Join-Path $TempDir $Artifact
    Write-Host "Downloading Ptechstack $Version ($Artifact)..."
    Invoke-WebRequest -Uri "$BaseUrl/$Artifact" -UseBasicParsing -OutFile $ZipPath

    try {
        $ChecksumsPath = Join-Path $TempDir "checksums.txt"
        Invoke-WebRequest -Uri "$BaseUrl/checksums.txt" -UseBasicParsing -OutFile $ChecksumsPath
        $expectedLine = Get-Content $ChecksumsPath | Where-Object { $_ -match "\s$([regex]::Escape($Artifact))$" } | Select-Object -First 1
        if ($expectedLine) {
            $expectedHash = ($expectedLine -split '\s+')[0].ToLowerInvariant()
            $actualHash = (Get-FileHash -Path $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
            if ($expectedHash -ne $actualHash) {
                throw "SHA-256 checksum mismatch for $Artifact!"
            }
            Write-Host "Verified SHA-256 checksum."
        }
    } catch {
        if ($_.Exception.Message -like "*checksum mismatch*") { throw }
    }

    $ExtractDir = Join-Path $TempDir "extract"
    Expand-Archive -Path $ZipPath -DestinationPath $ExtractDir -Force

    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item -Path (Join-Path $ExtractDir "ptechstack.exe") -Destination (Join-Path $InstallDir "ptechstack.exe") -Force
    $ApiBin = Join-Path $ExtractDir "ptechstack-api.exe"
    $InstalledApi = $false
    if (Test-Path $ApiBin) {
        Copy-Item -Path $ApiBin -Destination (Join-Path $InstallDir "ptechstack-api.exe") -Force
        $InstalledApi = $true
    }
    $WorkerBin = Join-Path $ExtractDir "ptechstack-worker.exe"
    $InstalledWorker = $false
    if (Test-Path $WorkerBin) {
        Copy-Item -Path $WorkerBin -Destination (Join-Path $InstallDir "ptechstack-worker.exe") -Force
        $InstalledWorker = $true
    }

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if ($UserPath -notlike "*$InstallDir*") {
        $NewPath = if ($UserPath) { "$UserPath;$InstallDir" } else { $InstallDir }
        [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
        Write-Host "Added $InstallDir to User PATH (restart terminal if needed)."
    }
    if ($env:Path -notlike "*$InstallDir*") {
        $env:Path = "$env:Path;$InstallDir"
    }

    Write-Host ""
    Write-Host "Installed ptechstack.exe to $InstallDir\ptechstack.exe" -ForegroundColor Green
    if ($InstalledApi) {
        Write-Host "Installed ptechstack-api.exe to $InstallDir\ptechstack-api.exe" -ForegroundColor Green
    }
    if ($InstalledWorker) {
        Write-Host "Installed ptechstack-worker.exe to $InstallDir\ptechstack-worker.exe" -ForegroundColor Green
    }
    Write-Host "Next: ptechstack doctor --fix; ptechstack budget"
} finally {
    Remove-Item -Recurse -Force $TempDir -ErrorAction SilentlyContinue
}
