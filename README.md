<p align="center">
  <img src="docs/images/banner.jpg" alt="Universal Pstack — Multi-AI Engineering Workflow Platform" width="100%" />
</p>

# Universal Pstack

[![CI](https://github.com/TranNhatPhi/universal-pstack/actions/workflows/ci.yml/badge.svg)](https://github.com/TranNhatPhi/universal-pstack/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/TranNhatPhi/universal-pstack)](https://github.com/TranNhatPhi/universal-pstack/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

> **Stop burning 70%+ of your AI tokens on bloated rules & vendor lock-in.**
> Universal Pstack is an open-source Rust CLI, **Progressive Disclosure** compiler, and community library ecosystem that keeps **Claude Code**, **Gemini CLI**, **Codex**, and **ChatGPT Web** in sync — with hard safety policies, isolated Git worktrees, and verifiable execution gates.

---

## Why Universal Pstack? (Fixing Traditional Pstack & Prompt-Pack Weaknesses)

| Weakness in Monolithic Rules / Traditional Pstack | Universal Pstack Solution |
| --- | --- |
| **Always-on Token Bloat** — Dumping all skills & checklists into `CLAUDE.md` burns thousands of input tokens on *every* turn | **Progressive Disclosure (`pstack sync --compact`)** compiles lean `<800`-token indexes; full skills load lazily on demand + `pstack budget` measures savings |
| **Over-Ceremony on Small Tasks** — Forcing 6 heavy steps for a 5-line bugfix | **Adaptive Ceremony Tiers (`--tier quick \| standard \| strict`)** match workflow weight to task risk |
| **Vendor Lock-In & Re-Explaining Context** — Copy-pasting repo context between Claude, Gemini, Codex, and ChatGPT | **One Source of Truth + Bounded `pstack context-pack --max-tokens`** shared across all 4 AIs |
| **Prompt-Only Safety & Self-Grading** — Agents skip tests, mutate files during review, or self-approve | **Rust Policy Engine + Evidence Gate + Independent Cross-Provider Reviewer** enforced in code |
| **Fragmented Team Libraries** — Hard to share custom workflows cleanly | **Community GitHub Packs (`pstack install github:owner/repo` & `pstack new-pack`)** validated before install |

<p align="center">
  <img src="docs/images/token-optimization.svg" alt="Universal Pstack Token Optimization vs Monolithic Prompt Packs" width="100%" />
</p>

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
| **ChatGPT Web** | `RemoteAssistantAdapter` | `.pstack/chatgpt/PROJECT_INSTRUCTIONS.md`, `SKILL_PACK.md`, `TASK_PACKET_TEMPLATE.md`, `mcp-manifest.json` |

---

## Quick Start

### 1. Install `pstack` CLI (1-line install, no Rust required)

**Windows (PowerShell):**

```powershell
irm https://raw.githubusercontent.com/TranNhatPhi/universal-pstack/main/scripts/install.ps1 | iex
```

**macOS & Linux:**

```bash
curl -fsSL https://raw.githubusercontent.com/TranNhatPhi/universal-pstack/main/scripts/install.sh | bash
```

<details>
<summary>Or build from source (requires Rust 1.80+)</summary>

```bash
git clone https://github.com/TranNhatPhi/universal-pstack.git
cd universal-pstack
cargo build --release -p pstack-cli
```

</details>

### 2. Initialize Universal Pstack in your repository

```bash
# Initialize pstack.yaml in your project
pstack init

# Install the built-in 5 core skills, 5 workflows, and baseline safety policy directly from GitHub
pstack install github:TranNhatPhi/universal-pstack --subdir registry

# Compile ultra-lean Progressive Disclosure indexes to Claude Code, Gemini CLI, Codex, and ChatGPT Web
pstack sync --compact

# Audit your always-on token footprint & per-turn token savings immediately
pstack budget
```

### 3. Install Community or Private GitHub Packs

```bash
# Install the official Pstack + Claude Code companion pack (or any community pack)
pstack install github:TranNhatPhi/pstack-claude-pack

# Re-sync all AI adapters
pstack sync
```

### 4. Run Multi-Agent Tasks with Approval, Worktree Isolation & Evidence Gates (v0.2)

<p align="center">
  <img src="docs/images/task-lifecycle.svg" alt="Verifiable Multi-Agent Task Lifecycle and Verification Gate" width="100%" />
</p>

```bash
# 1. Create a Task Contract with adaptive ceremony (--tier quick | standard | strict)
pstack task create --id TASK-001 --title "Add video upload" --objective "Allow MP4 uploads" --tier standard

# 1b. Build a strictly token-bounded context pack (prevents context bloat when switching AIs)
pstack context-pack --task TASK-001 --max-tokens 3500

# 2. Assign Developer (Claude Code) in an isolated Git worktree & independent Reviewer (Gemini CLI)
pstack task assign --id TASK-001 --role developer --provider claude-code --isolate
pstack task assign --id TASK-001 --role reviewer --provider gemini-cli

# 3. Walk through lifecycle with mandatory human plan approval and verification evidence
pstack task advance --id TASK-001 --to planning
pstack task advance --id TASK-001 --to waiting-approval
pstack task approve --id TASK-001
pstack task advance --id TASK-001 --to implementing
pstack task advance --id TASK-001 --to testing

# 4. Collect objective verification evidence before completing
pstack verify --task TASK-001 --cmd "tests=cargo test --workspace" --review-approved
pstack task advance --id TASK-001 --to reviewing
pstack task advance --id TASK-001 --to verifying
pstack task advance --id TASK-001 --to completed
pstack task status --id TASK-001
```

---

## Build & Publish Your Own Community Library (Like `pstack+claude`)

<p align="center">
  <img src="docs/images/community-pack-guide.svg" alt="Community Library Pack Ecosystem Guide" width="100%" />
</p>

Anyone can create a dedicated GitHub repository of skills, workflows, and policies for their favorite stack or AI tool:

```bash
pstack new-pack pstack-my-team
cd pstack-my-team
# Edit pstack-pack.yaml, skills/, workflows/, policies/
# Push to GitHub — others install with: pstack install github:<you>/pstack-my-team
```

See [`examples/community-pack-template/`](examples/community-pack-template/), [`examples/pstack-claude-pack/`](examples/pstack-claude-pack/), and [`COMMUNITY_PACKS.md`](COMMUNITY_PACKS.md) to get your pack listed!

---

## Repository Structure

```text
universal-pstack/
├── apps/
│   └── cli/                          # pstack Rust CLI (init, install, sync, validate, verify, task, worktree, new-pack, list)
├── crates/
│   ├── pstack-core/                  # Provider-agnostic domain models (Skill, Workflow, Policy, Pack, Task, Evidence)
│   ├── pstack-policy/                # Hard policy engine (read-only enforcement, protected paths, denied commands)
│   ├── pstack-registry/              # Multi-registry loader, SKILL.md parser, strict validator
│   ├── pstack-workflow/              # Task lifecycle state machine & shell verification runner
│   └── pstack-adapters/              # Claude Code, Gemini CLI, Codex & ChatGPT Web compilers
├── adapters/                         # Declarative adapter capability manifests
├── packages/
│   ├── skill-schema/                 # JSON Schema + TypeScript types for Universal Skill Format
│   └── workflow-schema/              # JSON Schema + TypeScript types for Workflows & Task Contracts
├── registry/                         # Built-in One Source of Truth (5 skills, 5 workflows, 3 agents, safety policy)
├── examples/
│   ├── community-pack-template/      # Forkable GitHub template for custom community packs
│   └── pstack-claude-pack/           # Example Pstack + Claude Code companion pack
├── tests/
│   └── conformance/                  # Zero-dependency schema & registry conformance verifier
└── docs/
    ├── architecture.md               # Locked architectural decisions & design blueprint
    └── images/                       # Visual banner & SVG workflow architecture guides
```

---

## Roadmap

- **v0.1 (Done)**: Universal Skill Format, Rust Core/CLI, 4 AI Adapters, 5 Core Skills & Workflows, Policy Engine, Verification Evidence Reports, GitHub Community Pack Installer (`pstack install` / `pstack new-pack`), Cross-platform GitHub Releases & 1-line installers.
- **v0.2 (Current)**: Task Contract persistence (`pstack task`), Coordinator role routing with enforced independent reviewer across providers, Git worktree isolation (`pstack worktree`), **Token Optimization Engine** (`pstack sync --compact`, `pstack budget`, `pstack context-pack`, `--tier quick/standard/strict`), and standalone GitHub pack publisher (`scripts/publish-pack.ps1`).
- **v0.3 (Next)**: ChatGPT MCP Server (`adapters/chatgpt/mcp-server`), Next.js Web Dashboard (`apps/dashboard`), Team RBAC, and Evaluation Benchmarks.

## Contributing & License

Contributions and community packs are welcome! Read [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`SECURITY.md`](SECURITY.md).
Licensed under the **MIT License** — see [`LICENSE`](LICENSE).
