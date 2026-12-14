<#
.SYNOPSIS
  Creates or updates the public Homebrew Tap repo (`TranNhatPhi/homebrew-tap`)
  with real SHA-256 checksums for a published Ptechstack GitHub Release.
.EXAMPLE
  .\scripts\publish-homebrew-tap.ps1 -Version 1.6.0
#>
param(
  [Parameter(Mandatory = $true)]
  [string]$Version,
  [string]$Owner = "TranNhatPhi",
  [string]$TapRepo = "homebrew-tap"
)

$ErrorActionPreference = "Continue"
$cleanVer = $Version.TrimStart("v")
$root = Split-Path -Parent $PSScriptRoot

Write-Host "==> Generating Formula/ptechstack.rb for v$cleanVer..." -ForegroundColor Cyan
node "$root\scripts\update-homebrew-formula.mjs" --version $cleanVer --repo "$Owner/ptechstack" --out "$root\deploy\homebrew\ptechstack.rb"
if ($LASTEXITCODE -ne 0) { throw "Failed to generate Homebrew formula." }

$tapFull = "$Owner/$TapRepo"
$exists = $true
cmd /c "gh repo view $tapFull >NUL 2>&1"
if ($LASTEXITCODE -ne 0) { $exists = $false }

if (-not $exists) {
  Write-Host "==> Creating public repository $tapFull..." -ForegroundColor Cyan
  gh repo create $tapFull --public --description "Official Homebrew tap for Ptechstack (Multi-AI Engineering Workflow CLI)" --add-readme
  if ($LASTEXITCODE -ne 0) { throw "Failed to create $tapFull" }
}

$tmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("ptechstack-tap-" + [System.Guid]::NewGuid().ToString("N").Substring(0, 8))
try {
  git clone "https://github.com/$tapFull.git" $tmpDir
  if ($LASTEXITCODE -ne 0) { throw "Failed to clone $tapFull" }

  $formulaDir = Join-Path $tmpDir "Formula"
  New-Item -ItemType Directory -Force -Path $formulaDir | Out-Null
  Copy-Item "$root\deploy\homebrew\ptechstack.rb" (Join-Path $formulaDir "ptechstack.rb") -Force

  Push-Location $tmpDir
  try {
    git add Formula/ptechstack.rb
    git commit -m "chore(formula): update ptechstack to v$cleanVer"
    if ($LASTEXITCODE -eq 0) {
      git push origin main
      if ($LASTEXITCODE -ne 0) { throw "git push failed" }
      Write-Host "`nPublished Homebrew tap! Users can now install with:" -ForegroundColor Green
      Write-Host "  brew tap $Owner/tap && brew install ptechstack" -ForegroundColor Yellow
    } else {
      Write-Host "Formula is already up to date at v$cleanVer." -ForegroundColor Yellow
    }
  } finally {
    Pop-Location
  }
} finally {
  if (Test-Path $tmpDir) { Remove-Item $tmpDir -Recurse -Force -ErrorAction SilentlyContinue }
}
