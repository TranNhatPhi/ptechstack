$ErrorActionPreference = "Stop"

$Repo = if ($env:PSTACK_REPO) { $env:PSTACK_REPO } else { "TranNhatPhi/universal-pstack" }
$InstallDir = if ($env:PSTACK_INSTALL_DIR) { $env:PSTACK_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "UniversalPstack\bin" }
$Artifact = "pstack-windows-x86_64.zip"

$Version = $env:PSTACK_VERSION
if (-not $Version) {
    $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ "User-Agent" = "universal-pstack-installer" }
    $Version = $release.tag_name
}

if (-not $Version) {
    throw "Could not determine latest release tag for $Repo. Ensure a release (e.g. v0.1.0) is published."
}

$BaseUrl = "https://github.com/$Repo/releases/download/$Version"
$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("pstack-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $TempDir | Out-Null

try {
    $ZipPath = Join-Path $TempDir $Artifact
    Write-Host "Downloading Universal Pstack $Version ($Artifact)..."
    Invoke-WebRequest -Uri "$BaseUrl/$Artifact" -OutFile $ZipPath

    try {
        $ChecksumsPath = Join-Path $TempDir "checksums.txt"
        Invoke-WebRequest -Uri "$BaseUrl/checksums.txt" -OutFile $ChecksumsPath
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
    Copy-Item -Path (Join-Path $ExtractDir "pstack.exe") -Destination (Join-Path $InstallDir "pstack.exe") -Force

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if ($UserPath -notlike "*$InstallDir*") {
        $NewPath = if ($UserPath) { "$UserPath;$InstallDir" } else { $InstallDir }
        [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
        $env:Path = "$env:Path;$InstallDir"
        Write-Host "Added $InstallDir to User PATH (restart terminal if needed)."
    }

    Write-Host ""
    Write-Host "Installed pstack.exe to $InstallDir\pstack.exe" -ForegroundColor Green
    Write-Host "Next: pstack init; pstack install github:$Repo --subdir registry; pstack sync"
} finally {
    Remove-Item -Recurse -Force $TempDir -ErrorAction SilentlyContinue
}
