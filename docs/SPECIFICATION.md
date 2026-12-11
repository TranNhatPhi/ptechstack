# Ptechstack Ecosystem Specification v1.0

> **Status**: Active · **Spec Version**: `1.0.0` · **Applies to**: Ptechstack `v1.5+` · **License**: MIT
>
> This document is the technical constitution of the **Ptechstack Open AI Development Ecosystem**. Every core crate, CLI command, API endpoint, MCP tool, IDE extension, custom adapter, and community pack MUST conform to the contracts defined here.

---

## 1. Product Vision & Four Core Principles

Ptechstack is an **open, provider-neutral AI development ecosystem** enabling engineering teams and open-source communities to author Agent Skills, workflows, and hard safety policies once and execute them verifiably across any AI coding agent or IDE with minimal token overhead.

1. **One Core**: All products (`ptechstack` CLI, `ptechstack-api`, `ptechstack-worker`, Rust MCP server, GitHub Action, Web Dashboard, IDE extensions) share one pure-Rust core engine (`crates/ptechstack-*`) and one set of versioned JSON Schema contracts. No downstream client re-implements divergent domain logic.
2. **Open Ecosystem**: External developers can build, sign, and distribute **Skills**, **Workflows**, **Policies**, **Community Packs**, and **Declarative Custom AI Adapters** without forking Ptechstack's Rust core.
3. **Interoperability**: Zero vendor lock-in. Native Progressive Disclosure compilation for 7+ AI platforms, standard MCP (`2024-11-05`), OpenTelemetry OTLP/JSON (`resourceSpans`), and typed cross-AI handoff packets anchored to `pinned_commit_sha`.
4. **Community First**: The Open Marketplace (`marketplace/index.json`) serves all publishers equally — official and third-party packs share identical schema validation, cryptographic Ed25519 publisher signing, dependency/compatibility metadata, and CLI/Web discovery.

---

## 2. Layered System Architecture

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│ LAYER 4 · COMMUNITY & DISTRIBUTION                                           │
│ Open Marketplace (marketplace/index.json) · Community Packs · Custom Adapters│
│ NPM (ptechstack) · GitHub Marketplace Action · Homebrew · VS Code · JetBrains│
├──────────────────────────────────────────────────────────────────────────────┤
│ LAYER 3 · INTERFACES & COLLABORATION                                         │
│ CLI (ptechstack) · Axum Team API (ptechstack-api + Postgres + OIDC/GitHub)   │
│ Remote Worker (ptechstack-worker) · Dual-Transport Rust MCP (stdio / --http) │
│ Local-First Web Dashboard · VS Code & JetBrains Extensions · Helm Chart      │
├──────────────────────────────────────────────────────────────────────────────┤
│ LAYER 2 · UNIVERSAL CONTRACTS & STANDARDS (schemas/ & packages/*)            │
│ Skill · Workflow · TaskContract · AdapterManifest · PackManifest · Policy    │
│ EvaluationReport · HandoffPacket · MarketplaceIndex                          │
├──────────────────────────────────────────────────────────────────────────────┤
│ LAYER 1 · ONE CORE ENGINE (7 Pure-Rust Crates — Zero C/OpenSSL deps)         │
│ ptechstack-core · ptechstack-policy · ptechstack-registry                    │
│ ptechstack-workflow · ptechstack-adapters · ptechstack-mcp · ptechstack-eval │
└──────────────────────────────────────────────────────────────────────────────┘
```

---

## 3. Core Contracts & Universal Standards

All ecosystem data structures are formally specified with JSON Schema Draft 2020-12 and validated automatically in CI (`tests/conformance/`):

| Contract | Canonical Schema Path | Owner Crate |
| --- | --- | --- |
| **Universal Skill Format** | [`packages/skill-schema/skill.schema.json`](../packages/skill-schema/skill.schema.json) | `ptechstack-core`, `ptechstack-registry` |
| **Universal Workflow Format** | [`packages/workflow-schema/workflow.schema.json`](../packages/workflow-schema/workflow.schema.json) | `ptechstack-core`, `ptechstack-workflow` |
| **Task Contract** | [`packages/workflow-schema/task-contract.schema.json`](../packages/workflow-schema/task-contract.schema.json) | `ptechstack-core`, `ptechstack-workflow` |
| **Custom Adapter Manifest** | [`schemas/adapter-manifest.schema.json`](../schemas/adapter-manifest.schema.json) | `ptechstack-adapters` |
| **Community Pack Manifest** | [`schemas/pack-manifest.schema.json`](../schemas/pack-manifest.schema.json) | `ptechstack-registry` |
| **Safety Policy Definition** | [`schemas/policy.schema.json`](../schemas/policy.schema.json) | `ptechstack-policy` |
| **Evaluation Benchmark Result** | [`schemas/evaluation.schema.json`](../schemas/evaluation.schema.json) | `ptechstack-eval` |
| **Cross-AI Handoff Packet** | [`schemas/handoff-packet.schema.json`](../schemas/handoff-packet.schema.json) | `ptechstack-workflow`, `ptechstack-mcp` |
| **Open Marketplace Index** | [`marketplace/index.schema.json`](../marketplace/index.schema.json) | `ptechstack-registry` |

### 3.1 Progressive Disclosure Contract
Every built-in and custom adapter MUST implement **two-layer compilation** when `--compact` is enabled (default):
- **Layer 1 (Always-On Index)**: Target ceiling `< 800 tokens/turn` (benchmark ~377 tokens) containing only hard project invariants and a 1-line trigger table pointing to lazy skills.
- **Layer 2 (On-Demand Assets)**: Full `SKILL.md`, `references/`, `scripts/`, and `schemas/` stored on disk and loaded exclusively when a task matches the skill's trigger.

---

## 4. Adapter Architecture & Extensibility

Adapters fall into three tiers:
1. **Built-in Local Agent Adapters**: `claude-code`, `gemini-cli`, `codex`, `cursor` (`.cursor/rules/*.mdc`, `alwaysApply: false`), `copilot` (`.github/instructions/*.instructions.md`), `windsurf` (`.windsurf/rules/*.md`, `trigger: model_decision`).
2. **Built-in Remote Assistant Adapter**: `chatgpt-web` (`.ptechstack/chatgpt/*` + MCP manifest).
3. **Pluggable Declarative Custom Adapters** (`.ptechstack/adapters/<id>.yaml` or `.ptechstack/packs/*/adapters/<id>.yaml`):
   - Validated against [`schemas/adapter-manifest.schema.json`](../schemas/adapter-manifest.schema.json).
   - **Hard Path Safety**: `root_index_path`, `skills_dir`, and `skill_file_pattern` MUST be relative paths and MUST NOT contain `..`, root prefixes, or escape `project_root`.
   - Automatically discovered and compiled during `ptechstack sync --compact` and listed in `ptechstack adapters`.

---

## 5. MCP Tool Contract (`2024-11-05`)

The native Rust MCP server (`ptechstack mcp` over stdio, or `ptechstack mcp --http --port 8787`) exposes **8 deterministic JSON-RPC 2.0 tools**:

1. `ptechstack.get_project_context` — Compact index (rules, skill metadata, workflows, policies).
2. `ptechstack.search_skills` — Keyword search + on-demand lazy `SKILL.md` retrieval.
3. `ptechstack.get_workflow` — Ordered steps, role bindings, approval and completion gates.
4. `ptechstack.get_token_budget` — Always-on vs. lazy token audit across all 7+ adapters.
5. `ptechstack.create_task` — Creates `TaskContract` (auto-capturing `pinned_commit_sha`) + Markdown packet.
6. `ptechstack.get_task_status` — Lifecycle state, approval, assignments, and evidence report.
7. `ptechstack.submit_review` — Records independent read-only review verdict into `.ptechstack/evidence/`.
8. `ptechstack.get_handoff_packet` — Returns typed, token-bounded `HandoffPacket` (`pinned_commit_sha`, diff stat, test results, `next_action`) on demand without replaying chat transcripts.

---

## 6. Community Pack Specification & Open Marketplace Architecture

Every standalone community pack MUST contain a root `ptechstack-pack.yaml` conforming to [`schemas/pack-manifest.schema.json`](../schemas/pack-manifest.schema.json):

- **Identity & Versioning**: `id` (kebab-case), `name`, `version` (SemVer), `author`, `license`.
- **Compatibility**: optional `ptechstack_compat` SemVer range (e.g. `">=1.4.0 <2.0.0"`).
- **Dependencies**: optional `dependencies` array of other pack IDs/sources (`["ptechstack-core"]`).
- **Deprecation**: optional `deprecated` object (`{ "reason": "...", "replacement": "..." }`).
- **Contents**: any combination of `skills/*/SKILL.md`, `workflows/*.yaml`, `policies/*.yaml`, `adapters/*.yaml`.

### Marketplace Lifecycle
1. Publisher creates pack (`npx ptechstack new-pack <id>`) and validates (`ptechstack validate --registry .`).
2. Publisher generates an Ed25519 keypair (`ptechstack keygen`), signs the pack (`ptechstack sign --pack . --private-key <hex>`), and includes their `public_key` (hex) in their PR to `marketplace/index.json`.
3. CI runs `tests/conformance/validate-marketplace.mjs` + registry checks automatically.
4. Once merged, the pack appears live across `ptechstack marketplace`, Axum Team API, Web Dashboard, and GitHub Pages Ecosystem Hub.

---

## 7. Security & Trust Model

1. **Asymmetric Publisher Signing (Ed25519 + Merkle SHA-256 — Recommended for Public Marketplace)**:
   - Every file in the pack (excluding `ptechstack-pack.sig.json`) is hashed with SHA-256 and rolled into a deterministic sorted Merkle root (`root_sha256`).
   - Canonical payload (`schema_version\nkey_id\nroot_sha256\nsigned_at`) is signed with the publisher's **Ed25519 private key** (`algorithm: "ed25519+merkle-sha256"`).
   - Anyone verifies the pack offline using only the publisher's **Ed25519 public key** (`ptechstack verify-pack --pack <dir> --public-key <hex> --require-key`) without ever sharing a secret!
2. **Symmetric Team Signing (HMAC-SHA256 + Merkle SHA-256)**:
   - Retained for private enterprise/CI pipelines using shared secrets (`--key` / `PTECHSTACK_SIGNING_KEY`).
3. **Hard Runtime Guardrails (`ptechstack-policy`)**:
   - Read-only enforcement for `architect` and `reviewer` roles.
   - Independent cross-provider review enforcement in `Coordinator`.
   - Command denylists in `PolicyEngine` enforced by both CLI and Remote Cloud Worker (`ptechstack-worker`).
   - 5-role workspace RBAC (`Owner`, `Admin`, `Developer`, `Reviewer`, `Viewer`) with OIDC JWT & GitHub SSO group mapping in `ptechstack-api`.

---

## 8. Governance, Compatibility & Versioning Policy

- Full contributor governance and RFC workflow are defined in [`GOVERNANCE.md`](../GOVERNANCE.md) and [`CODE_OF_CONDUCT.md`](../CODE_OF_CONDUCT.md).
- **Single-Source Version Management**: Workspace versions across `Cargo.toml`, `package.json`, `packages/*`, `extensions/*`, and Homebrew formulas are synchronized via `node scripts/sync-version.mjs <version>`.
- **SemVer Guarantee**:
  - Adding optional schema fields (`#[serde(default)]`), new adapters, or new MCP tools = **MINOR** (`1.x.0`).
  - Breaking contract or CLI changes = **MAJOR** (`2.0.0`), preceded by a `[RFC]` Discussion and a deprecation cycle.

---

## 9. Ecosystem Roadmap

- **Phase 1 — Foundation Excellence (`v1.5.0`)**: Ecosystem Specification v1.0, full Universal JSON Schema suite (9 schemas), single-source version sync, Ed25519 asymmetric publisher signing, pack compatibility/dependencies/deprecation metadata, and 3-OS CI matrix (Linux, Windows, macOS) + E2E verification.
- **Phase 2 — Open Ecosystem Growth (`v1.6+`)**: Public `crates.io` + Homebrew Tap + VS Code / Open VSX Marketplace releases, remote marketplace index fetching (`--registry-url`), automated pack security scanning (`scripts/` static audit), and publisher key directory.
- **Phase 3 — Collaboration & Scale (`v2.0`)**: Multi-tenant Cloud Registry service, signed artifact provenance (SLSA/Sigstore), team policy inheritance, and community showcase program.
