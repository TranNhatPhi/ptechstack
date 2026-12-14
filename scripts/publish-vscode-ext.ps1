<#
.SYNOPSIS
  Packages the Ptechstack VS Code / Cursor / Windsurf extension (.vsix)
  and optionally publishes it to Open VSX (Cursor/Windsurf) and/or Visual Studio Marketplace.
.EXAMPLE
  .\scripts\publish-vscode-ext.ps1
  .\scripts\publish-vscode-ext.ps1 -OpenVsxToken $env:OVSX_PAT
  .\scripts\publish-vscode-ext.ps1 -VsceToken $env:VSCE_PAT
#>
param(
  [string]$OpenVsxToken = $env:OVSX_PAT,
  [string]$VsceToken = $env:VSCE_PAT
)

$ErrorActionPreference = "Continue"
$extDir = Join-Path (Split-Path -Parent $PSScriptRoot) "extensions\vscode"

Push-Location $extDir
try {
  Write-Host "==> Running VS Code extension tests..." -ForegroundColor Cyan
  node test.mjs
  if ($LASTEXITCODE -ne 0) { throw "VS Code extension tests failed" }

  Write-Host "==> Packaging .vsix..." -ForegroundColor Cyan
  npx -y @vscode/vsce package --no-dependencies
  if ($LASTEXITCODE -ne 0) { throw "vsce package failed" }

  $vsix = Get-ChildItem -Filter "ptechstack-vscode-*.vsix" | Sort-Object LastWriteTime -Descending | Select-Object -First 1
  if (-not $vsix) { throw "Could not find packaged .vsix file" }
  Write-Host "Packaged: $($vsix.FullName)" -ForegroundColor Green

  if ($OpenVsxToken) {
    Write-Host "==> Publishing $($vsix.Name) to Open VSX (Cursor / Windsurf / VSCodium)..." -ForegroundColor Cyan
    npx -y ovsx publish $vsix.FullName -p $OpenVsxToken
    if ($LASTEXITCODE -ne 0) { throw "Open VSX publish failed" }
    Write-Host "Published to Open VSX!" -ForegroundColor Green
  } else {
    Write-Host "Tip: pass -OpenVsxToken <PAT> (from https://open-vsx.org/user-settings/tokens) to publish to Cursor/Windsurf Open VSX." -ForegroundColor DarkGray
  }

  if ($VsceToken) {
    Write-Host "==> Publishing $($vsix.Name) to Visual Studio Marketplace..." -ForegroundColor Cyan
    npx -y @vscode/vsce publish --packagePath $vsix.FullName -p $VsceToken
    if ($LASTEXITCODE -ne 0) { throw "VS Marketplace publish failed" }
    Write-Host "Published to Visual Studio Marketplace!" -ForegroundColor Green
  } else {
    Write-Host "Tip: pass -VsceToken <PAT> (Azure DevOps Marketplace Manage PAT) to publish to VS Code Marketplace." -ForegroundColor DarkGray
  }
} finally {
  Pop-Location
}
