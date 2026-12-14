<#
.SYNOPSIS
  Publishes all Ptechstack workspace crates to crates.io in strict dependency order.
  Requires: `cargo login <CRATES_IO_TOKEN>` already configured.
.EXAMPLE
  .\scripts\publish-crates.ps1 -DryRun
  .\scripts\publish-crates.ps1
#>
param(
  [switch]$DryRun
)

$ErrorActionPreference = "Continue"

$crates = @(
  "ptechstack-core",
  "ptechstack-policy",
  "ptechstack-registry",
  "ptechstack-workflow",
  "ptechstack-adapters",
  "ptechstack-mcp",
  "ptechstack-eval",
  "ptechstack-cli"
)

foreach ($crate in $crates) {
  Write-Host "`n==> Publishing $crate ..." -ForegroundColor Cyan
  if ($DryRun) {
    if ($crate -eq "ptechstack-core") {
      cargo publish -p $crate --dry-run
    } else {
      cargo package -p $crate --no-verify --list
    }
    if ($LASTEXITCODE -ne 0) { throw "Dry-run packaging failed for $crate" }
  } else {
    cargo publish -p $crate
    if ($LASTEXITCODE -ne 0) {
      throw "Failed to publish $crate"
    }
    Write-Host "Waiting 25s for crates.io index propagation..." -ForegroundColor DarkGray
    Start-Sleep -Seconds 25
  }
}

Write-Host "`nDone! Users can now install with: cargo install ptechstack-cli" -ForegroundColor Green
