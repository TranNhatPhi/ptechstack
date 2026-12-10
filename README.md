# Universal Pstack

[![CI](https://github.com/TranNhatPhi/universal-pstack/actions/workflows/ci.yml/badge.svg)](https://github.com/TranNhatPhi/universal-pstack/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/TranNhatPhi/universal-pstack)](https://github.com/TranNhatPhi/universal-pstack/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

> **Multi-AI Engineering Workflow Platform** — One source of truth for **Claude Code**, **Gemini CLI**, **Codex**, and **ChatGPT Web**.

Universal Pstack is an open-source standard, Rust Core/CLI engine, and community library ecosystem that normalizes how AI agents investigate codebases, design architectures, write code with TDD, review changes independently, and verify results with objective evidence — without locking your team into a single AI provider.

---

## Why Universal Pstack?

1. **One Source of Truth**: Author skills (`SKILL.md`), workflows (`*.yaml`), and safety policies (`*.yaml`) once; compile them natively to `CLAUDE.md`/`.claude/`, `GEMINI.md`/`.gemini/`, `AGENTS.md`/`.agents/`, and ChatGPT Web Packs/MCP.
2. **Provider-Agnostic Core**: Zero vendor lock-in in `pstack-core`, `pstack-workflow`, `pstack-policy`, and `pstack-registry`.
3. **Verifiable Execution**: The workflow state machine forbids jumping `TESTING -> COMPLETED` without recorded test results, review approval, and evidence artifacts.
4. **Community Library Ecosystem**: Anyone can create, publish, and install standalone GitHub packs (e.g., `pstack-claude-pack`, `pstack-rust`, `pstack-security`) with a single `pstack install github:<owner>/<repo>` command.

---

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

# Compile to Claude Code, Gemini CLI, Codex, and ChatGPT Web at once
pstack sync
```

### 3. Install Community or Private GitHub Packs

```bash
# Install any community pack from GitHub (automatically validated before registration)
pstack install github:<owner>/<pack-repo>

# Or install a local pack (such as the bundled Claude extension example)
pstack install ./examples/pstack-claude-pack

# Re-sync all AI adapters
pstack sync
```

### 4. Validate & Collect Verification Evidence

```bash
# Validate registry, skills, workflows, and packs
pstack validate

# Run automated verification and emit .pstack/evidence/TASK-001.json
pstack verify --task TASK-001 --cmd "tests=cargo test --workspace" --review-approved
```

---

## Build & Publish Your Own Community Library (Like `pstack+claude`)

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
│   └── cli/                          # pstack Rust CLI (init, install, sync, validate, verify, new-pack, list)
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
    └── architecture.md               # Locked architectural decisions & design blueprint
```

---

## Roadmap

- **v0.1 (Current MVP)**: Universal Skill Format, Rust Core/CLI, 4 AI Adapters, 5 Core Skills & Workflows, Policy Engine, Verification Evidence Reports, GitHub Community Pack Installer (`pstack install` / `pstack new-pack`).
- **v0.2**: Multi-agent Coordinator, Git worktree isolation, independent cross-provider review automation.
- **v0.3**: Next.js Web Dashboard, ChatGPT MCP Server, Team RBAC, and Evaluation Benchmarks.

## Contributing & License

Contributions and community packs are welcome! Read [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`SECURITY.md`](SECURITY.md).
Licensed under the **MIT License** — see [`LICENSE`](LICENSE).
