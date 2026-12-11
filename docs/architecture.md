# Ptechstack — Architecture Overview (v1.5)

> For the normative contracts, schemas, trust model, and governance rules, see the **[Ptechstack Ecosystem Specification v1.0](SPECIFICATION.md)**.
> The original v0.1 MVP blueprint is preserved for historical reference in [`archive/architecture-blueprint-v0.1.md`](archive/architecture-blueprint-v0.1.md).

---

## 1. Architectural Pillars

| Dimension | Current Architecture (`v1.5`) |
| --- | --- |
| **Core Engine (One Core)** | 7 pure-Rust crates (`ptechstack-core`, `policy`, `registry`, `workflow`, `adapters`, `mcp`, `eval`) compiled with zero C/OpenSSL dependencies into 3 binaries: `ptechstack`, `ptechstack-api`, and `ptechstack-worker`. |
| **Distribution & Hybrid Deployment** | Local-first CLI (`npx ptechstack`, native binaries, Homebrew, `crates.io`) + optional self-hosted Team Stack (`Axum REST API` + `PostgreSQL 16` + `OIDC/GitHub SSO` + `Remote Workers` + `Kubernetes Helm Chart`). |
| **AI Platform Interoperability** | 7 built-in Progressive Disclosure adapters (**Claude Code, Gemini CLI, OpenAI Codex, ChatGPT Web, Cursor, GitHub Copilot, Windsurf**) + pluggable declarative YAML adapters (`.ptechstack/adapters/*.yaml` — e.g. Cline, Aider, Zed, Amazon Q). |
| **Agent Integration & Handoff** | Pure-Rust dual-transport MCP server (`ptechstack mcp` stdio & `--http --port 8787`, 8 tools), typed cross-AI `HandoffPacket` anchored to `pinned_commit_sha`, and OpenTelemetry OTLP/JSON export. |
| **Trust & Marketplace** | Open Community Marketplace Index (`marketplace/index.json`) with automated CI validation, pack versioning/dependencies/compatibility, and **Ed25519 asymmetric publisher signing** (`ptechstack keygen` / `sign` / `verify-pack`) alongside team HMAC-SHA256. |

---

## 2. Workspace Layout

```text
ptechstack/
├── crates/
│   ├── ptechstack-core/          # Domain types, Universal Skill/Workflow/TaskContract, token estimator
│   ├── ptechstack-policy/        # Hard safety guardrails, read-only enforcement, 5-role RBAC
│   ├── ptechstack-registry/      # Multi-registry loader, SKILL.md parser, importer, Ed25519/HMAC signing, marketplace
│   ├── ptechstack-workflow/      # State machine, Coordinator, Git worktrees, BudgetAnalyzer, HandoffPacket, OTel
│   ├── ptechstack-adapters/      # 7 native AI compilers + pluggable declarative CustomAdapterManifest engine
│   ├── ptechstack-mcp/           # Pure-Rust JSON-RPC 2.0 MCP Server (stdio + HTTP, 8 tools)
│   └── ptechstack-eval/          # 4-dimension Evaluation Benchmark Engine (0-100 / A-F)
├── apps/
│   ├── cli/                      # `ptechstack` single-binary CLI
│   ├── api/                      # `ptechstack-api` Axum 0.8 REST API + PostgreSQL + OIDC/GitHub SSO + Worker queue
│   ├── worker/                   # `ptechstack-worker` remote execution agent with hard PolicyEngine checks
│   └── dashboard/                # Local-first 7-screen Web Dashboard & REST UI
├── schemas/                      # Universal Contracts (adapter, pack, policy, evaluation, handoff JSON Schemas)
├── packages/
│   ├── npm-cli/                  # Zero-dependency NPM/npx distribution wrapper (`ptechstack`)
│   ├── skill-schema/             # Universal Skill JSON Schema + TypeScript types
│   └── workflow-schema/          # Workflow & TaskContract JSON Schemas + TypeScript types
├── marketplace/                  # Open Community Registry Index (`index.json` + `index.schema.json`)
├── extensions/
│   ├── vscode/                   # VS Code / Cursor / Windsurf extension (.vsix)
│   └── jetbrains/                # JetBrains IDE Kotlin plugin
├── deploy/
│   ├── helm/ptechstack/          # Production Kubernetes Helm v2 Chart
│   └── homebrew/ptechstack.rb    # macOS / Linux Homebrew Formula
├── site/                         # Live Ecosystem Hub (Calculator + Marketplace + Adapter YAML Builder)
├── action.yml                    # Official GitHub Marketplace Action (PR Token Budget & Eval Gate)
└── tests/conformance/            # Automated schema, registry, and marketplace conformance verifiers
```

---

## 3. Data & Execution Flow

1. **Author / Import Once**: Author skills/workflows/policies under `.ptechstack/registry/` (or convert legacy files via `ptechstack import ./CLAUDE.md`) and optionally install signed packs from `marketplace/index.json`.
2. **Validate & Compile**: `ptechstack sync --compact` validates all skills/policies and generates lean `<400`-token root trigger indexes + lazy-loaded skill modules across all 7 built-in adapters and any discovered custom YAML adapters.
3. **Execute & Hand Off Verifiably**: Tasks capture `pinned_commit_sha`, enforce human approval gates, isolate agent work in Git worktrees, and hand off across providers via bounded `ptechstack handoff` / MCP `get_handoff_packet` with objective test & review evidence recorded in `.ptechstack/evidence/`.
4. **Observe & Gate in CI**: `ptechstack eval`, `ptechstack telemetry` (OTLP/JSON), and `TranNhatPhi/ptechstack@v1.5.0` enforce token budgets and quality grades on every Pull Request.
