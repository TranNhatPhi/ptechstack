<#
.SYNOPSIS
One-shot GitHub Launch & Ecosystem Publisher for Ptechstack:
1. Pushes main branch of TranNhatPhi/ptechstack
2. Configures GitHub Description, 12 SEO Topics, and enables Discussions
3. Cleans up legacy v0.2.6 release and old pstack-pack-template repo (if still present)
4. Publishes ptechstack-nextjs-pack, ptechstack-python-ai-pack, and ptechstack-rust-pack
   as standalone public GitHub repos and adds SEO topics to all 5 companion repos.
#>

$ErrorActionPreference = "Stop"

Write-Host "=== 1. Pushing latest main to TranNhatPhi/ptechstack ===" -ForegroundColor Cyan
git push origin main

Write-Host "`n=== 2. Setting Description, 12 SEO Topics & Discussions on TranNhatPhi/ptechstack ===" -ForegroundColor Cyan
gh repo edit TranNhatPhi/ptechstack `
  --description "Stop burning AI tokens on bloated rules. Rust CLI & Progressive Disclosure workflow engine for Claude Code, Gemini CLI, Codex & ChatGPT Web." `
  --add-topic claude-code --add-topic gemini-cli --add-topic codex --add-topic chatgpt `
  --add-topic agent-skills --add-topic mcp --add-topic token-optimization --add-topic ai-agents `
  --add-topic multi-agent --add-topic rust --add-topic developer-tools --add-topic llm-workflow `
  --enable-discussions

Write-Host "`n=== 3. Cleaning up legacy v0.2.6 release and old pstack-pack-template repo ===" -ForegroundColor Cyan
try { gh release delete v0.2.6 --repo TranNhatPhi/ptechstack --cleanup-tag --yes 2>$null } catch { Write-Host "  (v0.2.6 already removed)" }
try { gh repo delete TranNhatPhi/pstack-pack-template --yes 2>$null } catch { Write-Host "  (pstack-pack-template already removed)" }

Write-Host "`n=== 4. Publishing 3 new ecosystem packs (Next.js, Python AI, Rust) ===" -ForegroundColor Cyan
$packs = @(
  @{
    Dir = ".\examples\ptechstack-nextjs-pack"
    Repo = "ptechstack-nextjs-pack"
    Desc = "Official Next.js App Router, TypeScript & perf/a11y review pack for Ptechstack"
    Topics = @("ptechstack", "nextjs", "typescript", "frontend", "agent-skills")
  },
  @{
    Dir = ".\examples\ptechstack-python-ai-pack"
    Repo = "ptechstack-python-ai-pack"
    Desc = "Official Python AI & LLM eval/cost-safety pack for Ptechstack"
    Topics = @("ptechstack", "python", "llm", "ai-engineering", "agent-skills")
  },
  @{
    Dir = ".\examples\ptechstack-rust-pack"
    Repo = "ptechstack-rust-pack"
    Desc = "Official Rust backend, async & safety audit pack for Ptechstack"
    Topics = @("ptechstack", "rust", "backend", "clippy", "agent-skills")
  }
)

foreach ($p in $packs) {
  $exists = $false
  try {
    gh repo view "TranNhatPhi/$($p.Repo)" --json name 2>$null | Out-Null
    if ($LASTEXITCODE -eq 0) { $exists = $true }
  } catch { $exists = $false }

  if (-not $exists) {
    .\scripts\publish-pack.ps1 -PackDir $p.Dir -RepoName $p.Repo -Description $p.Desc
  } else {
    Write-Host "  Repo TranNhatPhi/$($p.Repo) already exists, skipping create."
  }

  $topicArgs = @("repo", "edit", "TranNhatPhi/$($p.Repo)")
  foreach ($t in $p.Topics) { $topicArgs += "--add-topic"; $topicArgs += $t }
  & gh @topicArgs
}

Write-Host "`n=== 5. Ensuring Topics on existing Claude & Template packs ===" -ForegroundColor Cyan
gh repo edit TranNhatPhi/ptechstack-claude-pack --add-topic ptechstack --add-topic claude-code --add-topic agent-skills --add-topic code-review
gh repo edit TranNhatPhi/ptechstack-pack-template --add-topic ptechstack --add-topic agent-skills --add-topic template

Write-Host "`nALL DONE! Ecosystem launched:" -ForegroundColor Green
Write-Host "  Core:      https://github.com/TranNhatPhi/ptechstack"
Write-Host "  Claude:    https://github.com/TranNhatPhi/ptechstack-claude-pack"
Write-Host "  Next.js:   https://github.com/TranNhatPhi/ptechstack-nextjs-pack"
Write-Host "  Python AI: https://github.com/TranNhatPhi/ptechstack-python-ai-pack"
Write-Host "  Rust:      https://github.com/TranNhatPhi/ptechstack-rust-pack"
Write-Host "  Template:  https://github.com/TranNhatPhi/ptechstack-pack-template"
Write-Host "`nNext: Upload docs/images/banner.jpg in GitHub Settings -> Social preview, then post from docs/launch-posts.md!"
