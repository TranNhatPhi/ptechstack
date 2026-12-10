<#
.SYNOPSIS
One-shot GitHub Launch & Ecosystem Automation Script for Ptechstack.
1. Pushes latest main branch to origin
2. Sets GitHub Description, 12 high-impact Topics, and enables Discussions on TranNhatPhi/ptechstack
3. Cleans up old v0.2.6 release and legacy pstack-pack-template repo (safely skips if already deleted)
4. Publishes all 3 new official stack packs (Next.js, Python AI, Rust) and attaches SEO topics to all 5 packs
#>

$ErrorActionPreference = "Stop"

if (-not (Get-Command gh -ErrorAction SilentlyContinue)) {
    throw "GitHub CLI (gh) is required."
}

$Owner = (gh api user --jq ".login").Trim()
Write-Host "Authenticated GitHub user: $Owner" -ForegroundColor Cyan

Write-Host "`n[1/4] Pushing latest main branch..." -ForegroundColor Yellow
git push origin main

Write-Host "`n[2/4] Updating GitHub Description, 12 Topics, and Discussions on $Owner/ptechstack..." -ForegroundColor Yellow
gh repo edit "$Owner/ptechstack" `
  --description "Stop burning AI tokens on bloated rules. Rust CLI & Progressive Disclosure workflow engine for Claude Code, Gemini CLI, Codex & ChatGPT Web." `
  --add-topic claude-code --add-topic gemini-cli --add-topic codex --add-topic chatgpt `
  --add-topic agent-skills --add-topic mcp --add-topic token-optimization --add-topic ai-agents `
  --add-topic multi-agent --add-topic rust --add-topic developer-tools --add-topic llm-workflow `
  --enable-discussions

Write-Host "`n[3/4] Cleaning up legacy v0.2.6 release & pstack-pack-template repo (if present)..." -ForegroundColor Yellow
try {
    gh release delete v0.2.6 --repo "$Owner/ptechstack" --cleanup-tag --yes 2>$null
    Write-Host "  Deleted legacy release v0.2.6" -ForegroundColor Green
} catch {
    Write-Host "  v0.2.6 already removed (skipped)" -ForegroundColor DarkGray
}
try {
    gh repo delete "$Owner/pstack-pack-template" --yes 2>$null
    Write-Host "  Deleted legacy repo $Owner/pstack-pack-template" -ForegroundColor Green
} catch {
    Write-Host "  pstack-pack-template already removed (skipped)" -ForegroundColor DarkGray
}

Write-Host "`n[4/4] Publishing & tagging official Ptechstack community packs..." -ForegroundColor Yellow
$NewPacks = @(
    @{
        Dir = ".\examples\ptechstack-nextjs-pack"
        Name = "ptechstack-nextjs-pack"
        Desc = "Official Next.js App Router, TypeScript & perf/a11y skill pack for Ptechstack"
        Topics = @("ptechstack", "nextjs", "typescript", "react", "claude-code", "agent-skills")
    },
    @{
        Dir = ".\examples\ptechstack-python-ai-pack"
        Name = "ptechstack-python-ai-pack"
        Desc = "Official Python AI & LLM pipeline engineering skill pack for Ptechstack"
        Topics = @("ptechstack", "python", "llm", "ai-agents", "pydantic", "agent-skills")
    },
    @{
        Dir = ".\examples\ptechstack-rust-pack"
        Name = "ptechstack-rust-pack"
        Desc = "Official Rust backend & systems engineering skill pack for Ptechstack"
        Topics = @("ptechstack", "rust", "axum", "clippy", "claude-code", "agent-skills")
    }
)

foreach ($p in $NewPacks) {
    $exists = $false
    try {
        gh repo view "$Owner/$($p.Name)" --json name 2>$null | Out-Null
        if ($LASTEXITCODE -eq 0) { $exists = $true }
    } catch { $exists = $false }

    if (-not $exists) {
        & .\scripts\publish-pack.ps1 -PackDir $p.Dir -RepoName $p.Name -Description $p.Desc
    } else {
        Write-Host "  Repo $Owner/$($p.Name) already exists — skipping creation." -ForegroundColor DarkGray
    }

    $topicArgs = @("repo", "edit", "$Owner/$($p.Name)")
    foreach ($t in $p.Topics) { $topicArgs += @("--add-topic", $t) }
    & gh @topicArgs | Out-Null
    Write-Host "  Tagged $Owner/$($p.Name) with topics: $($p.Topics -join ', ')" -ForegroundColor Green
}

# Tag existing 2 companion packs as well
gh repo edit "$Owner/ptechstack-claude-pack" --add-topic ptechstack --add-topic claude-code --add-topic agent-skills --add-topic code-review | Out-Null
gh repo edit "$Owner/ptechstack-pack-template" --add-topic ptechstack --add-topic agent-skills --add-topic template | Out-Null

Write-Host "`nAll 6 Ptechstack GitHub repos are live, cleaned, and SEO-tagged!" -ForegroundColor Green
Write-Host "Next:"
Write-Host "  1. Upload docs/images/banner.jpg in GitHub -> Settings -> Social preview"
Write-Host "  2. Open docs/launch-posts.md and publish to Show HN, Reddit, X, Viblo, and Awesome Lists!"
