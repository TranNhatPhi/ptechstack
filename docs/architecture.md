# Ptechstack — Architecture Blueprint (v0.1)

## 1. Architectural Decisions (Locked)

| Dimension | Decision | Rationale |
| --- | --- | --- |
| **Distribution Model** | **Hybrid (Local-first MVP → Cloud Registry/Team later)** | Developers get immediate zero-infra value via the `ptechstack` CLI; cloud API, shared registry, and RBAC layer cleanly on top of the same schemas. |
| **Execution Environment** | **Local machine first** (with provider/executor interfaces ready for remote sandboxes) | Claude Code, Gemini CLI, and Codex already run natively on local repos; avoids premature cloud sandbox cost. |
| **Core Stack** | **Rust Core & CLI + TypeScript Schemas/SDK/Dashboard** | Rust provides strict state machines, policy enforcement, and a fast single-binary CLI; TypeScript powers JSON Schema tooling, MCP integrations, and the future Web Dashboard. |

## 2. Core Principles

1. **One Source of Truth**: Skills (`SKILL.md`), workflows (`*.yaml`), agents (`*.yaml`), and policies (`*.yaml`) live once under `registry/` (or `.ptechstack/` in a target project) and compile out to each AI's native format.
2. **Provider-Agnostic Core**: `ptechstack-core`, `ptechstack-registry`, `ptechstack-workflow`, and `ptechstack-policy` contain zero Claude, Gemini, Codex, or ChatGPT logic.
3. **Verifiable Execution**: The workflow state machine enforces that a task cannot transition from `TESTING` or `VERIFYING` to `COMPLETED` without recorded verification evidence (`tests_passed`, `review_completed`, `evidence_recorded`).
4. **Instruction vs. Policy Separation**: Prompts tell agents *how* to work; `ptechstack-policy` enforces *hard boundaries* (e.g. read-only review agents, blocked destructive commands, protected paths).

## 3. Adapter Taxonomy

Adapters are split into two explicit categories in `crates/ptechstack-adapters`:

- **`LocalAgentAdapter`** (direct repo & shell access):
  - **Claude Code** → `CLAUDE.md`, `.claude/skills/`, `.claude/agents/`, `.claude/settings.json`
  - **Gemini CLI** → `GEMINI.md`, `.gemini/skills/`, `.gemini/agents/`, `.gemini/settings.json`
  - **Codex** → `AGENTS.md`, `.agents/skills/`, `.codex/config.toml`
- **`RemoteAssistantAdapter`** (remote/browser planning & review):
  - **ChatGPT Web** → `.ptechstack/chatgpt/` (Project Instructions, Skill Pack, Task Packet template, Review Checklist, and MCP Tool Manifest for Business/Enterprise workspaces)

## 4. Workspace Layout

- `crates/ptechstack-core` — Domain types (`Skill`, `Workflow`, `Policy`, `AgentRole`, `TaskContract`, `TaskState`, `EvidenceReport`, `ProjectConfig`)
- `crates/ptechstack-policy` — Deterministic policy enforcement engine
- `crates/ptechstack-registry` — Local registry loader, YAML/frontmatter parser, and strict validator
- `crates/ptechstack-workflow` — Task lifecycle state machine, `TaskStore` (`.ptechstack/runs/*.json` & Markdown Task Packets), `Coordinator` (independent cross-provider review enforcement), `WorktreeManager` (`ptechstack/<task>/<role>` Git worktree isolation), and shell evidence verifier
- `crates/ptechstack-adapters` — Native target compilers for Claude Code, Gemini CLI, Codex, and ChatGPT Web
- `apps/cli` — `ptechstack` CLI (`init`, `install`, `sync`, `validate`, `verify`, `task`, `worktree`, `new-pack`, `list`)
- `packages/skill-schema` & `packages/workflow-schema` — JSON Schemas + TypeScript SDK types
- `registry/` — Built-in starter catalog (5 skills, 5 workflows, 3 agent roles, default safety policy)
- `examples/ptechstack-claude-pack` & `examples/community-pack-template` — Standalone GitHub-publishable community library packs (with `scripts/publish-pack.ps1`)
