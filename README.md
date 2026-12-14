<p align="center">
  <img src="docs/images/banner.jpg" alt="Ptechstack — Multi-AI Engineering Workflow Platform" width="100%" />
</p>

<h1 align="center">Ptechstack</h1>

<p align="center">
  <strong>Cut ~88% of always-on AI token bloat. Write skills &amp; policies once, run everywhere.</strong><br/>
  A fast, pure-Rust CLI &amp; Progressive Disclosure engine for <strong>Claude Code</strong>, <strong>Gemini CLI</strong>, <strong>OpenAI Codex</strong>, <strong>ChatGPT Web</strong>, <strong>Cursor</strong>, <strong>GitHub Copilot</strong>, and <strong>Windsurf</strong>.
</p>

<p align="center">
  <a href="https://www.npmjs.com/package/ptechstack"><img src="https://img.shields.io/npm/v/ptechstack?color=cb3837&logo=npm" alt="npm" /></a>
  <a href="https://marketplace.visualstudio.com/items?itemName=trannhatphi.ptechstack-vscode"><img src="https://img.shields.io/visual-studio-marketplace/v/trannhatphi.ptechstack-vscode?label=VS%20Code%20Marketplace&logo=visualstudiocode&color=007acc" alt="VS Code Marketplace" /></a>
  <a href="https://open-vsx.org/extension/trannhatphi/ptechstack-vscode"><img src="https://img.shields.io/open-vsx/v/trannhatphi/ptechstack-vscode?label=Open%20VSX%20(Cursor%2FWindsurf)&color=a855f7" alt="Open VSX" /></a>
  <a href="https://github.com/TranNhatPhi/homebrew-tap"><img src="https://img.shields.io/badge/Homebrew-TranNhatPhi%2Ftap-f59e0b?logo=homebrew&logoColor=white" alt="Homebrew Tap" /></a>
  <a href="https://trannhatphi.github.io/ptechstack"><img src="https://img.shields.io/badge/Website-Live%20Ecosystem%20Hub-22d3ee?style=flat" alt="Website" /></a>
  <a href="https://github.com/TranNhatPhi/ptechstack/actions/workflows/ci.yml"><img src="https://github.com/TranNhatPhi/ptechstack/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/TranNhatPhi/ptechstack/releases"><img src="https://img.shields.io/github/v/release/TranNhatPhi/ptechstack" alt="Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-blue.svg" alt="License: MIT" /></a>
</p>

---

## Core Optimization Highlights (Why Developers Switch to Ptechstack)

> **Most AI coding setups silently burn 70–90% of your input tokens** by stuffing every checklist, review guide, and workflow into always-loaded `CLAUDE.md` / prompt files — while still relying on fragile "prompt-only safety" and locking you into a single AI tool.

| Optimization Pillar | What Ptechstack Does | Concrete Impact |
| --- | --- | --- |
| **1. Progressive Disclosure (`sync --compact`)** | Compiles `CLAUDE.md`, `GEMINI.md`, and `AGENTS.md` into an ultra-lean `<400`-token trigger index; full `SKILL.md` & `references/` load **lazily only when needed**. | **-88.6% always-on input tokens/turn** (`~3,316` → `~377 tokens`) + sharper model focus |
| **2. Real-Time Token Auditing (`ptechstack budget`)** | Scans root rule files vs. lazy skill assets in milliseconds and flags any rule file exceeding your token threshold (`--max-always-on`). | Instant visibility into context bloat before it hits your API bill |
| **3. Strictly Bounded Context (`context-pack`)** | Packages Task Contract + `git diff --stat` into a deterministic file capped at `--max-tokens` (e.g., `3500`) for seamless handoff across AIs. | Eliminates re-explaining repos & stops accidental mega-diff token spikes |
| **4. Adaptive Ceremony (`--tier quick \| standard \| strict`)** | Matches workflow weight to task risk: small fixes run `tdd → verify` (`quick`), while major features run full approval + review (`standard`/`strict`). | **Zero over-ceremony** — save 3–4× turns & tokens on routine bugfixes |
| **5. Multi-AI Cost Routing & Hard Rust Guardrails** | Route long-context exploration/review to Gemini CLI, coding to Claude/Codex, planning to ChatGPT — with Rust enforcing read-only boundaries, command allowlists, canonical workspace path containment, Git worktree isolation (`--isolate`), and evidence gates. | Lower model cost per role + verifiable test/review evidence before completion |

---

## Ptechstack vs. Traditional Monolithic Rules & Prompt Packs

| Pain Point in Monolithic Rules / Raw Prompt Packs | Ptechstack Solution | Optimization Gain |
| --- | --- | --- |
| **Always-on Token Bloat** — Every chat turn pays for unused checklists & playbooks | Progressive Disclosure (`ptechstack sync --compact`) + `ptechstack budget` | **~88.6% fewer always-on tokens/turn** |
| **Over-Ceremony on Small Tasks** — 5-line bugfix triggers 6 heavy steps | Adaptive Ceremony Tiers (`--tier quick \| standard \| strict`) | Faster cycles, zero wasted planning turns |
| **Vendor Lock-In & Context Drift** — Copy-pasting rules across 7+ AI tools | One Source of Truth → native sync + bounded `ptechstack handoff` | Write once, compile consistent Progressive Disclosure indexes across 7+ AIs |
| **Prompt-Only Safety & Self-Grading** — Agents skip tests or self-approve | Rust Policy Engine + Evidence Gate + Independent Cross-Provider Reviewer | Objective, reproducible verification |
| **Hard-to-Share Team Workflows** — No standard packaging or validation | GitHub Packs (`ptechstack install github:owner/repo` + `new-pack`) | Reusable, auto-validated community libraries |

<p align="center">
  <img src="docs/images/token-optimization.svg" alt="Ptechstack Token Optimization vs Monolithic Prompt Packs" width="100%" />
</p>

<details open>
<summary><strong>Measured token benchmark (reproducible on v1.5+ via <code>npx ptechstack budget</code> — 7 skills, 16 assets)</strong></summary>

```text
$ ptechstack sync --compact
Synced claude-code (local_agent, mode=compact/progressive) -> 20 file(s)
Synced gemini-cli (local_agent, mode=compact/progressive) -> 19 file(s)
Synced codex (local_agent, mode=compact/progressive) -> 18 file(s)
Synced chatgpt-web (remote_assistant, mode=compact/progressive) -> 4 file(s)

$ ptechstack budget
Ptechstack — Token Budget Report
======================================
Always-on threshold: 800 tokens/turn

Always-on rule files (loaded every turn):
  - CLAUDE.md      ~  377 tokens (1510 bytes)
  - GEMINI.md      ~  377 tokens (1510 bytes)
  - AGENTS.md      ~  377 tokens (1510 bytes)

Lazy-loaded skill assets: 16 file(s), ~2939 total tokens (loaded ONLY on demand)
Monolithic baseline (if all skills were always-on): ~3316 tokens/turn
Ptechstack always-on average:                 ~377 tokens/turn
Estimated per-turn input token savings:             88.6%
```

</details>

---

## Architecture & Multi-AI Sync Flow

<p align="center">
  <img src="docs/images/architecture-flow.svg" alt="One Source of Truth to Native Multi-AI Sync Architecture" width="100%" />
</p>

## Supported AI Adapters

| Adapter | Category | Generated Outputs |
| --- | --- | --- |
| **Claude Code** | `LocalAgentAdapter` | `CLAUDE.md`, `.claude/skills/`, `.claude/agents/`, `.claude/settings.json` |
| **Gemini CLI** | `LocalAgentAdapter` | `GEMINI.md`, `.gemini/skills/`, `.gemini/agents/`, `.gemini/settings.json` |
| **OpenAI Codex** | `LocalAgentAdapter` | `AGENTS.md`, `.agents/skills/`, `.codex/config.toml` |
| **ChatGPT Web** | `RemoteAssistantAdapter` | `.ptechstack/chatgpt/PROJECT_INSTRUCTIONS.md`, `SKILL_PACK.md`, `TASK_PACKET_TEMPLATE.md`, `mcp-manifest.json` |
| **Cursor** | `LocalAgentAdapter` | `.cursor/rules/ptechstack-core.mdc` (`alwaysApply: true`), `.cursor/rules/<skill>.mdc` (`alwaysApply: false` lazy load) |
| **GitHub Copilot** | `LocalAgentAdapter` | `.github/copilot-instructions.md`, `.github/instructions/<skill>.instructions.md` |
| **Windsurf** | `LocalAgentAdapter` | `.windsurf/rules/ptechstack-core.md` (`trigger: always_on`), `.windsurf/rules/<skill>.md` (`trigger: model_decision`) |
| **Custom Adapters (Cline, Aider, Roo Code...)** | `CustomExternalAdapter` | Declarative `.ptechstack/adapters/<id>.yaml` manifests (zero core fork required — see [`examples/custom-adapters/`](examples/custom-adapters/)) |

### Official GitHub Action (PR Token Budget & Eval Gate)

Add automated Progressive Disclosure token budget & Evaluation Grade PR comments in 6 lines:

```yaml
- uses: TranNhatPhi/ptechstack@v1.4.1
  with:
    max-always-on: 800
    min-score: 80
    comment-pr: true
```

---

## Quick Start

### 1. Install `ptechstack` (NPM / `npx` recommended — or 1-line binary installer, no Rust required)

**NPM / `npx` (Windows, macOS & Linux — installs `ptechstack`, `ptechstack-api` & `ptechstack-worker` with SHA-256 verification):**

```bash
# Install globally
npm install -g ptechstack

# Already have a bloated CLAUDE.md or .cursorrules? Auto-split & cut token burn in 1 command:
npx ptechstack import ./CLAUDE.md --dry-run
npx ptechstack import ./CLAUDE.md

# Or run diagnostics & auto-fix on any repo
npx ptechstack doctor --fix
```

**Windows (PowerShell direct binary):**

```powershell
irm https://raw.githubusercontent.com/TranNhatPhi/ptechstack/main/scripts/install.ps1 | iex
```

**macOS & Linux (direct binary):**

```bash
curl -fsSL https://raw.githubusercontent.com/TranNhatPhi/ptechstack/main/scripts/install.sh | bash
```

<details>
<summary>Or build from source (requires Rust 1.80+)</summary>

```bash
git clone https://github.com/TranNhatPhi/ptechstack.git
cd ptechstack
cargo build --release -p ptechstack-cli
```

</details>

### 1b. Auto-Convert Existing `CLAUDE.md` / `.cursorrules` in 1 Command (`v1.1`)

Already have a long `CLAUDE.md`, `GEMINI.md`, `AGENTS.md`, or `.cursorrules`? Preview and convert it into lazy-loaded `SKILL.md` skills automatically (saves a backup to `.ptechstack/backups/` before modifying anything):

```bash
npx ptechstack import ./CLAUDE.md --dry-run
npx ptechstack import ./CLAUDE.md
```

<details open>
<summary><strong>Live output from <code>npx ptechstack@1.1.0 import</code> (6,356 → 510 tokens/turn — 92.0% saved)</strong></summary>

```text
Ptechstack Import — Monolithic Rules -> Progressive Disclosure
================================================================
Source file:    ./CLAUDE.md
Mode:           DRY RUN (no files modified)
Extracted:      15 lazy-loaded skill(s), 0 root invariant(s)
  - core-optimization-highlights-...       (~ 460 tokens, RW, implementation)
  - architecture-multi-ai-sync-flow        (~  38 tokens, RO, architecture)
  - supported-ai-adapters                  (~ 141 tokens, RW, implementation)
  ...

Before (monolithic always-on):  ~ 6356 tokens/turn
After  (compact root index):    ~  510 tokens/turn
Estimated per-turn savings:       92.0%
```

</details>

### 2. Initialize Ptechstack in your repository

```bash
# Initialize ptechstack.yaml in your project
ptechstack init

# Install the built-in 5 core skills, 5 workflows, and baseline safety policy (short alias)
ptechstack add core

# Compile ultra-lean Progressive Disclosure indexes to all 7 built-in AI platforms (+ custom YAML adapters)
ptechstack sync --compact

# Audit your always-on token footprint & per-turn token savings immediately
ptechstack budget
```

### 3. Install Official Stack & Community Packs

```bash
# Mix & match official packs with short aliases (or any `github:<owner>/<repo>`)
ptechstack add claude       # Subagent review & security audit
ptechstack add nextjs       # Next.js App Router, TS & perf/a11y
ptechstack add python-ai    # Python AI/LLM evals & token safety
ptechstack add rust         # Idiomatic Rust, async & unsafe review

# Re-sync all 7+ AI adapters in compact mode
ptechstack sync --compact
```

### 4. Run Multi-Agent Tasks with Approval, Worktree Isolation, Handoff & Evidence Gates

<p align="center">
  <img src="docs/images/task-lifecycle.svg" alt="Verifiable Multi-Agent Task Lifecycle and Verification Gate" width="100%" />
</p>

```bash
# 1. Create a Task Contract with adaptive ceremony (--tier quick | standard | strict)
ptechstack task create --id TASK-001 --title "Add video upload" --objective "Allow MP4 uploads" --tier standard

# 1b. Build a strictly token-bounded context pack or typed cross-AI handoff packet (with pinned commit SHA)
ptechstack context-pack --task TASK-001 --max-tokens 3500
ptechstack handoff --task TASK-001 --from claude-code --to gemini-cli --max-tokens 2000

# 2. Assign Developer (Claude Code) in an isolated Git worktree & independent Reviewer (Gemini CLI)
ptechstack task assign --id TASK-001 --role developer --provider claude-code --isolate
ptechstack task assign --id TASK-001 --role reviewer --provider gemini-cli

# 3. Walk through lifecycle with mandatory human plan approval and verification evidence
ptechstack task advance --id TASK-001 --to planning
ptechstack task advance --id TASK-001 --to waiting-approval
ptechstack task approve --id TASK-001
ptechstack task advance --id TASK-001 --to implementing
ptechstack task advance --id TASK-001 --to testing

# 4. Collect objective verification evidence before completing
ptechstack verify --task TASK-001 --cmd "tests=cargo test --workspace" --review-approved
ptechstack task advance --id TASK-001 --to reviewing
ptechstack task advance --id TASK-001 --to verifying
ptechstack task advance --id TASK-001 --to completed
ptechstack task status --id TASK-001
```

---

## Built-in MCP Server (v0.4 — Claude Code, Gemini CLI, Codex & ChatGPT Web)

Ptechstack includes a **dual-transport Model Context Protocol (MCP) server** exposing 8 tools (`get_project_context`, `search_skills`, `get_workflow`, `get_token_budget`, `create_task`, `get_task_status`, `submit_review`, `get_handoff_packet`):

- **Claude Code (1-line setup via `npx`):**
  ```bash
  claude mcp add ptechstack -- npx -y ptechstack mcp
  ```
- **Claude Desktop / Cursor / Windsurf / Gemini CLI / Codex (`npx` or native binary `stdio`):**
  ```json
  {
    "mcpServers": {
      "ptechstack": {
        "command": "npx",
        "args": ["-y", "ptechstack", "mcp", "--path", "/path/to/your-repo"]
      }
    }
  }
  ```
- **ChatGPT Web Custom MCP (HTTP endpoint with Bearer auth):**
  ```bash
  PTECHSTACK_MCP_TOKEN="your-secret" node adapters/chatgpt/mcp-server/index.mjs --http --port 8787 --path .
  ```

See full MCP tool reference & client configs in [`adapters/chatgpt/mcp-server/README.md`](adapters/chatgpt/mcp-server/README.md).

---

## Local-First Web Dashboard & Governance (v0.5 – v0.6)

Launch the 7-screen engineering dashboard (`Workspace Overview`, `Task Monitor + 1-Click Approval`, `Skill Registry`, `Workflow Explorer`, `Token Budget Analytics`, `Evaluations & Traces`, `Marketplace & Workers`) directly against your local repository with zero `npm install`:

```bash
npm run dashboard
# Open http://127.0.0.1:4173

# Run 4-dimension Evaluation Benchmark (CI quality gate)
ptechstack eval --min-score 80

# Check Workspace RBAC permissions & inspect OTel audit traces
ptechstack rbac --role reviewer --action approve-task
ptechstack audit
```

See [`apps/dashboard/README.md`](apps/dashboard/README.md) for local Dashboard API endpoints (`/api/overview`, `/api/tasks`, `/api/tasks/:id/approve`, `/api/skills`, `/api/workflows`, `/api/budget`).

---

## Team Axum REST API, PostgreSQL, OIDC/GitHub SSO & Workspace Doctor (v0.7 – v0.8)

Scale from a single machine to a team control plane with the pure-Rust **Axum 0.8 Team API** (`ptechstack-api` — packaged alongside `ptechstack` in every release), **PostgreSQL 16 persistence**, **OIDC JWT / GitHub OAuth SSO role sync**, **OpenTelemetry OTLP/JSON export**, and 1-command **Workspace Doctor**:

```bash
# 1. Diagnose workspace health & auto-fix to Grade A (100/100) across all 4 AI adapters
ptechstack doctor
ptechstack doctor --fix

# 2. Export local execution traces in standard OTLP/JSON (Jaeger / Grafana Tempo / OTel Collector)
ptechstack telemetry --limit 100 --out otlp-traces.json

# 3. Run the pure-Rust Axum Team API (supports PostgreSQL DATABASE_URL + OIDC/GitHub SSO + 5-Role RBAC)
DATABASE_URL="postgres://ptechstack:ptechstack_dev@127.0.0.1:5432/ptechstack" ptechstack-api
# Endpoints: /health, /api/auth/providers, /api/auth/whoami, /api/projects, /api/skills,
#            /api/workflows, /api/tasks, /api/tasks/{id}/approve, /api/evaluations, /api/telemetry/otlp

# 4. Boot full self-hosted stack (PostgreSQL 16 + Axum Team API + HTTP MCP + Web Dashboard)
docker compose up -d
```

See [`apps/api/README.md`](apps/api/README.md) for the full REST API, PostgreSQL & OIDC/GitHub SSO configuration reference.

---

## Remote Cloud Worker, VS Code Extension & Skill Marketplace UI (v0.9)

- **Remote Cloud Worker (`ptechstack-worker`, `apps/worker`)**: Pure-Rust background job runner packaged alongside `ptechstack` and `ptechstack-api`. Polls `/api/workers/claim`, enforces hard `PolicyEngine` command guardrails before spawning any subprocess, and submits verifiable `EvidenceReport` JSON + OTel spans back to the control plane.
  ```bash
  PTECHSTACK_API_URL="http://127.0.0.1:8080" ptechstack-worker --once
  ```
- **VS Code / Cursor / Windsurf Extension (`extensions/vscode/`)**: Zero-dependency IDE extension with live Status Bar token telemetry, Sidebar Explorer (Skills / Workflows / Tasks), and 6 Command Palette actions (`ptechstack.doctorFix`, `ptechstack.syncCompact`, `ptechstack.budget`, `ptechstack.eval`, `ptechstack.openDashboard`, `ptechstack.refresh`).
- **Team Skill Marketplace UI (`apps/dashboard`)**: 7th dashboard view for browsing verified community packs, filtering by category, 1-click pack installation, and live Remote Worker job monitoring.

---

## Production GA: Pack Signing, Kubernetes Helm Chart & JetBrains Plugin (v1.0.0)

- **Cryptographic Pack Signing (`ptechstack sign` & `ptechstack verify-pack`)**: Protect community and enterprise skill packs against supply-chain tampering with deterministic Merkle SHA-256 file manifests + HMAC-SHA256 signatures (`ptechstack-pack.sig.json`):
  ```bash
  ptechstack sign --pack ./examples/ptechstack-claude-pack --key "$PTECHSTACK_SIGNING_KEY"
  ptechstack verify-pack --pack ./examples/ptechstack-claude-pack --key "$PTECHSTACK_SIGNING_KEY" --require-key
  ```
- **Production Kubernetes Helm Chart (`deploy/helm/ptechstack/`)**: Deploy PostgreSQL 16, Axum Team API + HPA, Remote Cloud Workers + HPA, HTTP MCP Server, Web Dashboard, non-root `securityContext`, and Ingress routing in one command:
  ```bash
  helm upgrade --install ptechstack ./deploy/helm/ptechstack --namespace ptechstack --create-namespace
  ```
- **JetBrains IDE Plugin (`extensions/jetbrains/`)**: Native Kotlin plugin for IntelliJ IDEA, WebStorm, PyCharm, RustRover, and GoLand (Status Bar token budget widget, Workspace Tool Window, and `Tools → Ptechstack` actions).

See the full release history in [`CHANGELOG.md`](CHANGELOG.md).

---

## Build & Publish Your Own Community Library (Like `ptechstack+claude`)

<p align="center">
  <img src="docs/images/community-pack-guide.svg" alt="Community Library Pack Ecosystem Guide" width="100%" />
</p>

Anyone can create a dedicated GitHub repository of skills, workflows, and policies for their favorite stack or AI tool:

```bash
ptechstack new-pack ptechstack-my-team
cd ptechstack-my-team
# Edit ptechstack-pack.yaml, skills/, workflows/, policies/
# Push to GitHub — others install with: ptechstack install github:<you>/ptechstack-my-team
```

See [`examples/community-pack-template/`](examples/community-pack-template/), [`examples/ptechstack-claude-pack/`](examples/ptechstack-claude-pack/), and [`COMMUNITY_PACKS.md`](COMMUNITY_PACKS.md) to get your pack listed!

---

## Repository Structure

```text
ptechstack/
├── apps/
│   ├── api/                          # Pure-Rust Axum 0.8 Team REST API (PostgreSQL, OIDC/GitHub SSO, RBAC, Workers & OTLP)
│   ├── cli/                          # ptechstack Rust CLI (init, import, add/install, sync, doctor, sign, verify-pack, validate, verify, task, worktree, budget, mcp, eval, audit, rbac, telemetry)
│   ├── worker/                       # Pure-Rust Remote Cloud Worker runner with hard PolicyEngine command guardrails
│   └── dashboard/                    # Zero-dependency Local-First Web Dashboard & REST API (7 screens + Marketplace & Workers)
├── extensions/
│   ├── vscode/                       # Zero-dependency VS Code / Cursor / Windsurf extension (Status Bar + Explorer + 6 commands)
│   └── jetbrains/                    # Native Kotlin JetBrains IDE plugin (IntelliJ IDEA, WebStorm, PyCharm, RustRover, GoLand)
├── deploy/
│   └── helm/ptechstack/              # Production Kubernetes Helm v2 chart (StatefulSet, HPA, Ingress, non-root securityContext)
├── migrations/
│   └── 001_initial_schema.sql        # Production PostgreSQL schema (orgs, RBAC, skills, workflows, tasks, evals, audit)
├── CHANGELOG.md                      # Complete release changelog from v0.1.0 to v1.0.0 GA
├── Dockerfile.api                    # Multi-stage pure-Rust Docker image for ptechstack-api
├── Dockerfile.worker                 # Multi-stage pure-Rust Docker image for ptechstack-worker
├── docker-compose.yml                # Self-hosted PostgreSQL 16 + Axum API + Remote Worker + HTTP MCP + Web Dashboard stack
├── crates/
│   ├── ptechstack-core/                  # Provider-agnostic domain models (Skill, Workflow, Policy, Pack, Task, Evidence, Token)
│   ├── ptechstack-policy/                # Hard policy engine + 5-role RBAC enforcer (Owner, Admin, Developer, Reviewer, Viewer)
│   ├── ptechstack-registry/              # Multi-registry loader, SKILL.md parser, strict validator
│   ├── ptechstack-workflow/              # Task lifecycle state machine, Coordinator, Worktrees, Budget & OTel telemetry
│   ├── ptechstack-adapters/              # Claude Code, Gemini CLI, Codex & ChatGPT Web Progressive Disclosure compilers
│   ├── ptechstack-mcp/                   # Built-in Rust JSON-RPC 2.0 MCP Server (7 tools over stdio)
│   └── ptechstack-eval/                  # 4-dimension Evaluation Benchmark Engine & CI quality gate (0-100 / A-F)
├── adapters/                         # Declarative adapter capability manifests
├── packages/
│   ├── npm-cli/                      # Zero-dependency NPM wrapper (`npm install -g ptechstack` / `npx ptechstack`)
│   ├── skill-schema/                 # JSON Schema + TypeScript types for Universal Skill Format
│   └── workflow-schema/              # JSON Schema + TypeScript types for Workflows & Task Contracts
├── registry/                         # Built-in One Source of Truth (5 skills, 5 workflows, 3 agents, safety policy)
├── examples/
│   ├── community-pack-template/      # Forkable GitHub template for custom community packs
│   ├── ptechstack-claude-pack/       # Official Ptechstack + Claude Code companion pack
│   ├── ptechstack-nextjs-pack/       # Official Next.js App Router & TypeScript pack
│   ├── ptechstack-python-ai-pack/    # Official Python AI & LLM engineering pack
│   └── ptechstack-rust-pack/         # Official Rust backend & systems pack
├── tests/
│   └── conformance/                  # Zero-dependency schema & registry conformance verifier
└── docs/
    ├── architecture.md               # Locked architectural decisions & design blueprint
    └── images/                       # Visual banner & SVG workflow architecture guides
```

---

## Roadmap

- **v0.1 – v0.2 (Done)**: Universal Skill Format, Rust Core/CLI, 4 AI Adapters, 5 Core Skills & Workflows, Policy Engine, Verification Evidence Reports, GitHub Community Pack Installer (`ptechstack install` / `ptechstack new-pack`), Cross-platform Releases.
- **v0.3 (Done)**: Full **Ptechstack** brand & CLI, Task Contract persistence (`ptechstack task`), Coordinator role routing with enforced independent reviewer across providers, Git worktree isolation (`ptechstack worktree`), **Token Optimization Engine** (`ptechstack sync --compact`, `ptechstack budget`, `ptechstack context-pack`, `--tier quick/standard/strict`), and 5 official community packs.
- **v0.4 (Done)**: Built-in **Rust MCP Server (`ptechstack mcp`)** + zero-dependency **Dual-Transport HTTP/stdio MCP Server** (`adapters/chatgpt/mcp-server/`) exposing 7 tools, plus **GitHub Pages Landing Page** (`https://trannhatphi.github.io/ptechstack`) with interactive Token Savings Calculator.
- **v0.5 (Done)**: Zero-dependency **Local-First Web Dashboard & REST API** (`apps/dashboard`) with interactive Overview, Task Monitor & 1-Click Approval, Skill Registry, Workflow Explorer, and Token Budget Analytics.
- **v0.6 (Done)**: **Evaluation Benchmark Engine** (`crates/ptechstack-eval`, `ptechstack eval --min-score`), **5-Role RBAC** (`ptechstack rbac`), **OpenTelemetry Execution Traces & Audit Logs** (`ptechstack audit`, `.ptechstack/telemetry/*.jsonl`), and the 6th Dashboard view (**Evaluations & Traces**).
- **v0.7 (Done)**: Pure-Rust **Axum Team REST API** (`apps/api`) with Bearer auth + RBAC enforcement, production **PostgreSQL 16 schema** (`migrations/001_initial_schema.sql`), **Docker Compose self-hosting stack**, and **OpenTelemetry OTLP/JSON exporter** (`ptechstack telemetry` & `/api/telemetry/otlp`).
- **v0.8 (Done)**: Live **PostgreSQL persistence** (`tokio-postgres`) in `apps/api`, **OIDC JWT (HS256) & GitHub OAuth SSO** with org-group RBAC sync (`/api/auth/providers`, `/api/auth/whoami`), **`ptechstack doctor --fix`** one-command workspace optimizer, `Dockerfile.api` + dual binary releases (`ptechstack` + `ptechstack-api`), and Node 24 native GitHub Actions.
- **v0.9 (Done)**: Pure-Rust **Remote Cloud Worker (`apps/worker` / `ptechstack-worker`)** with hard PolicyEngine command guardrails & job queue API, **VS Code / Cursor / Windsurf Extension (`extensions/vscode/`)**, **7th Dashboard screen (Team Skill Marketplace + Remote Workers)**, and triple binary releases (`ptechstack` + `ptechstack-api` + `ptechstack-worker`).
- **v1.0.0 GA (Done)**: **Cryptographic Community Pack Signing** (`ptechstack sign` / `ptechstack verify-pack`), **Production Kubernetes Helm Chart** (`deploy/helm/ptechstack/`), **JetBrains IDE Plugin** (`extensions/jetbrains/`), full [`CHANGELOG.md`](CHANGELOG.md), and 7 automated CI verification suites.
- **v1.0.1 (Done)**: Official **NPM / `npx` distribution** (`npm install -g ptechstack`, `npx ptechstack doctor --fix`, `npx -y ptechstack mcp`), short stack aliases (`ptechstack add core|claude|nextjs|python-ai|rust`), automated NPM release publishing, and 8 CI verification suites.
- **v1.1.0 (Done)**: **`ptechstack import <CLAUDE.md|.cursorrules>`** — 1-command automatic converter that splits existing monolithic rule files into lazy-loaded `SKILL.md` skills with safety backups, `--dry-run` preview, and live **Before vs. After token savings report**.
- **v1.2.0 (Done)**: **7 AI Coding Platforms** — added native Progressive Disclosure adapters for **Cursor** (`.cursor/rules/*.mdc` with `alwaysApply: false`), **GitHub Copilot** (`.github/copilot-instructions.md` + `.github/instructions/*.instructions.md`), and **Windsurf** (`.windsurf/rules/*.md` with `trigger: model_decision`).
- **v1.3.0 (Done)**: **Typed Cross-AI Handoff Packets & Pinned Commit SHA** (`ptechstack handoff --from claude-code --to gemini-cli`, `TaskContract.pinned_commit_sha`, 8th MCP tool `ptechstack.get_handoff_packet`, and `GET /api/tasks/{id}/handoff`).
- **v1.4.0 – v1.4.1 (Done)**: **Open Ecosystem, True One Core & Community-First Architecture** — Open Community Registry Index (`marketplace/index.json`, `ptechstack marketplace`), Pluggable Declarative Custom Adapters (`.ptechstack/adapters/*.yaml` + `examples/custom-adapters/{cline,aider}.yaml`, `ptechstack adapters`), Native Pure-Rust HTTP MCP (`ptechstack mcp --http --port 8787`), Official GitHub Marketplace Action (`action.yml`), Live Ecosystem Hub (`site/`), and Open Governance ([`GOVERNANCE.md`](GOVERNANCE.md), [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)).
- **v1.5.0 (Done)**: **Ecosystem Specification v1.0, Universal Contracts, Ed25519 Publisher Signing & 3-OS CI** — Normative [`docs/SPECIFICATION.md`](docs/SPECIFICATION.md) + updated [`docs/architecture.md`](docs/architecture.md), complete **9 Universal JSON Schemas** (`schemas/` + `validate-schemas.mjs`), single-source version synchronizer (`scripts/sync-version.mjs`), pure-Rust **Ed25519 asymmetric publisher signing** (`ptechstack keygen`, `sign --private-key`, `verify-pack --public-key`), Marketplace v1.1 trust metadata (`version`, `ptechstack_compat`, `dependencies`, `publisher_public_key`), and **3-OS CI Matrix** (Linux, macOS, Windows).
- **v1.5.1 – v1.5.2 (Done)**: **Full Security & Reliability Hardening** (PolicyEngine read-only/allowlist/canonical paths, fail-closed API Auth + isolated `PTECHSTACK_WORKER_TOKEN` + Resource-Scoped RBAC, Rustls HTTPS Worker with timeout/redaction/atomic leases, strict PostgreSQL errors, and [Reproducible Benchmarks](docs/BENCHMARKS.md)).
- **v1.6.0 (Current — Public Marketplace Trust Engine & Multi-Store Distribution)**: **`ptechstack audit-pack`** (static security, symlink, secret-leak & SemVer `ptechstack_compat` auditor), **automatic pack dependency resolver & pre-install audit gate** in `ptechstack add/install`, **live HTTPS `--remote` Marketplace fetch**, **Homebrew Tap publisher** (`scripts/publish-homebrew-tap.ps1`), and **automated `.vsix` release & Open VSX / VS Marketplace publishing** in `release.yml`.

## Specification, Contributing, Governance & License

Read the **[Ptechstack Ecosystem Specification v1.0](docs/SPECIFICATION.md)**, **[Architecture Overview](docs/architecture.md)**, **[Reproducible Benchmarks (v1.5.1)](docs/BENCHMARKS.md)**, [`CONTRIBUTING.md`](CONTRIBUTING.md), [`GOVERNANCE.md`](GOVERNANCE.md), [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md), and [`SECURITY.md`](SECURITY.md).
Licensed under the **MIT License** — see [`LICENSE`](LICENSE).

---

## References & Upstream Attribution

Ptechstack is an independent, provider-agnostic open-source project built on top of open standards and documented extension architectures from the AI engineering ecosystem:

### Upstream Inspiration & Open-Source Repositories

- **[subhan-io/pstack](https://github.com/subhan-io/pstack)** *(MIT License)* — Upstream inspiration for structured AI engineering workflows and skill-based development. Ptechstack is an independent Rust re-architecture with its own branding, Progressive Disclosure token optimization, hard policy engine, and multi-AI adapter layer.
- **[openai/skills](https://github.com/openai/skills)** — Reference open directory structure for portable Agent Skills (`SKILL.md`, `references/`, `scripts/`, `schemas/`) and `AGENTS.md` conventions.
- **[Model Context Protocol (MCP)](https://modelcontextprotocol.io)** — Open standard for connecting remote AI assistants and external tools cleanly.

### Official Platform Articles & Technical Documentation

- **Anthropic — Claude Code Extension Architecture**: [Steering Claude Code: Skills, Hooks, Rules, Subagents & More](https://claude.com/resources/articles/steering-claude-code-skills-hooks-rules-subagents-and-more)
- **Google — Gemini CLI Extensions & Agent Skills**: [Gemini CLI Extensions Documentation](https://geminicli.com/docs/extensions/)
- **OpenAI — Skills & Plugins Architecture**: [OpenAI Skills Specification](https://developers.openai.com/plugins/concepts/skills)
- **OpenAI — ChatGPT Custom MCP Servers**: [Connecting Custom MCP Servers in ChatGPT](https://help.openai.com/en/articles/12584461-connecting-custom-mcp-servers-in-chatgpt)
