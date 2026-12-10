<p align="center">
  <img src="docs/images/banner.jpg" alt="Ptechstack — Multi-AI Engineering Workflow Platform" width="100%" />
</p>

# Ptechstack

[![CI](https://github.com/TranNhatPhi/ptechstack/actions/workflows/ci.yml/badge.svg)](https://github.com/TranNhatPhi/ptechstack/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/TranNhatPhi/ptechstack)](https://github.com/TranNhatPhi/ptechstack/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

> **Stop burning 70%+ of your AI tokens on bloated rules & vendor lock-in.**
> Ptechstack is an open-source Rust CLI, **Progressive Disclosure** compiler, and community library ecosystem that keeps **Claude Code**, **Gemini CLI**, **Codex**, and **ChatGPT Web** in sync — with hard safety policies, isolated Git worktrees, and verifiable execution gates.

---

## Why Ptechstack? (Fixing Monolithic Rules & Prompt-Pack Weaknesses)

| Weakness in Monolithic Rules / Raw Prompt Packs | Ptechstack Solution |
| --- | --- |
| **Always-on Token Bloat** — Dumping all skills & checklists into `CLAUDE.md` burns thousands of input tokens on *every* turn | **Progressive Disclosure (`ptechstack sync --compact`)** compiles lean `<800`-token indexes; full skills load lazily on demand + `ptechstack budget` measures savings |
| **Over-Ceremony on Small Tasks** — Forcing 6 heavy steps for a 5-line bugfix | **Adaptive Ceremony Tiers (`--tier quick \| standard \| strict`)** match workflow weight to task risk |
| **Vendor Lock-In & Re-Explaining Context** — Copy-pasting repo context between Claude, Gemini, Codex, and ChatGPT | **One Source of Truth + Bounded `ptechstack context-pack --max-tokens`** shared across all 4 AIs |
| **Prompt-Only Safety & Self-Grading** — Agents skip tests, mutate files during review, or self-approve | **Rust Policy Engine + Evidence Gate + Independent Cross-Provider Reviewer** enforced in code |
| **Fragmented Team Libraries** — Hard to share custom workflows cleanly | **Community GitHub Packs (`ptechstack install github:owner/repo` & `ptechstack new-pack`)** validated before install |

<p align="center">
  <img src="docs/images/token-optimization.svg" alt="Ptechstack Token Optimization vs Monolithic Prompt Packs" width="100%" />
</p>

<details open>
<summary><strong>Real measured output from <code>ptechstack budget</code> (7 skills, 6 workflows, 16 assets synced to all 4 AIs)</strong></summary>

```text
Ptechstack — Token Budget Report
======================================
Always-on threshold: 800 tokens/turn

Always-on rule files (loaded every turn):
  - CLAUDE.md      ~  377 tokens (1510 bytes)
  - GEMINI.md      ~  377 tokens (1510 bytes)
  - AGENTS.md      ~  377 tokens (1510 bytes)

Lazy-loaded skill assets: 16 file(s), ~2859 total tokens (loaded ONLY on demand)
Monolithic baseline (if all skills were always-on): ~3236 tokens/turn
Ptechstack always-on average:                 ~377 tokens/turn
Estimated per-turn input token savings:             88.3%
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

---

## Quick Start

### 1. Install `ptechstack` CLI (1-line install, no Rust required)

**Windows (PowerShell):**

```powershell
irm https://raw.githubusercontent.com/TranNhatPhi/ptechstack/main/scripts/install.ps1 | iex
```

**macOS & Linux:**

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

### 2. Initialize Ptechstack in your repository

```bash
# Initialize ptechstack.yaml in your project
ptechstack init

# Install the built-in 5 core skills, 5 workflows, and baseline safety policy directly from GitHub
ptechstack install github:TranNhatPhi/ptechstack --subdir registry

# Compile ultra-lean Progressive Disclosure indexes to Claude Code, Gemini CLI, Codex, and ChatGPT Web
ptechstack sync --compact

# Audit your always-on token footprint & per-turn token savings immediately
ptechstack budget
```

### 3. Install Official Stack & Community Packs

```bash
# Mix & match official packs for your stack (all validated before registration)
ptechstack install github:TranNhatPhi/ptechstack-claude-pack      # Subagent review & security audit
ptechstack install github:TranNhatPhi/ptechstack-nextjs-pack      # Next.js App Router, TS & perf/a11y
ptechstack install github:TranNhatPhi/ptechstack-python-ai-pack   # Python AI/LLM evals & token safety
ptechstack install github:TranNhatPhi/ptechstack-rust-pack        # Idiomatic Rust, async & unsafe review

# Re-sync all 4 AI adapters in compact mode
ptechstack sync --compact
```

### 4. Run Multi-Agent Tasks with Approval, Worktree Isolation & Evidence Gates (v0.2)

<p align="center">
  <img src="docs/images/task-lifecycle.svg" alt="Verifiable Multi-Agent Task Lifecycle and Verification Gate" width="100%" />
</p>

```bash
# 1. Create a Task Contract with adaptive ceremony (--tier quick | standard | strict)
ptechstack task create --id TASK-001 --title "Add video upload" --objective "Allow MP4 uploads" --tier standard

# 1b. Build a strictly token-bounded context pack (prevents context bloat when switching AIs)
ptechstack context-pack --task TASK-001 --max-tokens 3500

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
│   └── cli/                          # ptechstack Rust CLI (init, install, sync, validate, verify, task, worktree, new-pack, list)
├── crates/
│   ├── ptechstack-core/                  # Provider-agnostic domain models (Skill, Workflow, Policy, Pack, Task, Evidence)
│   ├── ptechstack-policy/                # Hard policy engine (read-only enforcement, protected paths, denied commands)
│   ├── ptechstack-registry/              # Multi-registry loader, SKILL.md parser, strict validator
│   ├── ptechstack-workflow/              # Task lifecycle state machine & shell verification runner
│   └── ptechstack-adapters/              # Claude Code, Gemini CLI, Codex & ChatGPT Web compilers
├── adapters/                         # Declarative adapter capability manifests
├── packages/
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
- **v0.3 (Current)**: Full **Ptechstack** brand & CLI, Task Contract persistence (`ptechstack task`), Coordinator role routing with enforced independent reviewer across providers, Git worktree isolation (`ptechstack worktree`), **Token Optimization Engine** (`ptechstack sync --compact`, `ptechstack budget`, `ptechstack context-pack`, `--tier quick/standard/strict`), and standalone GitHub pack publisher (`scripts/publish-pack.ps1`).
- **v0.4 (Next)**: ChatGPT MCP Server (`adapters/chatgpt/mcp-server`), Next.js Web Dashboard (`apps/dashboard`), Team RBAC, and Evaluation Benchmarks.

## Contributing & License

Contributions and community packs are welcome! Read [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`SECURITY.md`](SECURITY.md).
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
