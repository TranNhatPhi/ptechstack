<#
.SYNOPSIS
Publishes a local Universal Pstack pack directory (e.g. .\examples\pstack-claude-pack)
as a standalone public GitHub repository so anyone can run `pstack install github:<owner>/<repo>`.

.EXAMPLE
.\scripts\publish-pack.ps1 -PackDir .\examples\pstack-claude-pack -RepoName pstack-claude-pack -Description "Pstack + Claude Code Extension Pack for Universal Pstack"

.EXAMPLE
.\scripts\publish-pack.ps1 -PackDir .\examples\community-pack-template -RepoName pstack-pack-template -Description "Template repository for creating custom Universal Pstack libraries" -AsTemplate
#>

param(
    [Parameter(Mandatory = $true)]
    [string]$PackDir,

    [Parameter(Mandatory = $true)]
    [string]$RepoName,

    [string]$Description = "Community library pack for Universal Pstack",

    [switch]$AsTemplate
)

$ErrorActionPreference = "Stop"

$ResolvedPack = (Resolve-Path $PackDir).Path
if (-not (Test-Path (Join-Path $ResolvedPack "pstack-pack.yaml"))) {
    throw "Directory '$ResolvedPack' does not contain a pstack-pack.yaml manifest."
}

if (-not (Get-Command gh -ErrorAction SilentlyContinue)) {
    throw "GitHub CLI (gh) is required. Install from https://cli.github.com/"
}

$StageDir = Join-Path ([System.IO.Path]::GetTempPath()) ("pstack-publish-" + $RepoName + "-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $StageDir | Out-Null

try {
    Write-Host "Staging pack from $ResolvedPack -> $StageDir"
    Copy-Item -Path (Join-Path $ResolvedPack "*") -Destination $StageDir -Recurse -Force
    $HiddenGh = Join-Path $ResolvedPack ".github"
    if (Test-Path $HiddenGh) {
        Copy-Item -Path $HiddenGh -Destination $StageDir -Recurse -Force
    }

    Push-Location $StageDir
    try {
        git init -b main
        git add .
        git commit -m "feat: initial release of $RepoName for Universal Pstack"

        gh repo create $RepoName --public --description $Description --source=. --remote=origin --push

        if ($AsTemplate) {
            $Owner = (gh api user --jq ".login").Trim()
            gh api -X PATCH "repos/$Owner/$RepoName" -f is_template=true | Out-Null
            Write-Host "Enabled GitHub Template Repository flag on $Owner/$RepoName" -ForegroundColor Cyan
        }

        Write-Host ""
        Write-Host "Published $RepoName successfully!" -ForegroundColor Green
        Write-Host "Community install command: pstack install github:<your-handle>/$RepoName"
    } finally {
        Pop-Location
    }
} finally {
    Remove-Item -Recurse -Force $StageDir -ErrorAction SilentlyContinue
}
