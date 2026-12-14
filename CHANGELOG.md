# Changelog — Ptechstack

All notable milestones of **Ptechstack** from initial release through **v1.6.0**.

## [1.6.0] — Public Marketplace Trust Engine, Remote Index, Homebrew Tap & Automated VSIX Releases
- **Community Pack Static Security Auditor (`ptechstack audit-pack <DIR>`)**: Scans any pack for symlink escapes, leaked credentials (`ghp_`, `github_pat_`, `AKIA`, PEM private keys), dangerous script payloads (`| sh`, `/dev/tcp/`, `nc -e`, `rm -rf /`), SemVer `ptechstack_compat` mismatches, and deprecation notices with a structured 0–100 score and risk level.
- **Dependency Resolver & Pre-Install Security Gate (`ptechstack install` / `add`)**: Automatically resolves pack IDs/aliases from `marketplace/index.json`, runs `audit-pack` before registering (blocking critical findings unless `--force`), surfaces deprecation warnings, and recursively installs declared `dependencies` with cycle detection (`--no-deps` to skip).
- **Live Remote Marketplace Index (`ptechstack marketplace --remote [--registry-url]`)**: Pure-Rust `reqwest` (`rustls-tls`) HTTPS client that fetches the latest live `marketplace/index.json` directly from GitHub or a custom team registry URL and caches it to `.ptechstack/marketplace-cache.json`.
- **Homebrew Tap & VS Code / Open VSX Store Automation**: Added `scripts/publish-homebrew-tap.ps1` (creates/updates `TranNhatPhi/homebrew-tap` with live SHA-256 checksums), `scripts/publish-vscode-ext.ps1`, and automated `.vsix` packaging & optional Open VSX / VS Marketplace publishing in `.github/workflows/release.yml`.

## [1.5.2] — Complete Security Audit Remediation (PS-001 → PS-012 Closed)
- **Worker Pure-Rust TLS (`reqwest` + `rustls-tls`) & Execution Limits (`PS-005`, `PS-011`)**: Replaced raw plaintext `TcpStream` HTTP client in `ptechstack-worker` with pure-Rust `rustls-tls` HTTPS client, enforcing `https://` for all remote non-loopback hosts, adding per-command execution timeout (`PTECHSTACK_JOB_TIMEOUT_SECS`, default 300s), 64 KiB output byte cap, and automatic secret redaction (`Bearer`, `ghp_`, `github_pat_`, `sk-`, `AKIA`).
- **API Token Role Lock & Isolated Worker Credentials (`PS-002`, `PS-010`)**: `PTECHSTACK_API_TOKEN` now ALWAYS resolves to server-side `api_token_role` (never trusts client `X-Ptechstack-Role` header in any mode). Added dedicated `PTECHSTACK_WORKER_TOKEN` (`PrincipalKind::Worker`) isolated strictly to `RbacAction::ExecuteWorkerJob` and `ViewResults`.
- **Resource-Scoped Multi-Tenant RBAC (`PS-010`)**: Added `PrincipalKind::{User, Service, Worker, Publisher}`, `ResourceScope { org_id, project_id }`, and `RbacEnforcer::check_scoped(...)` preventing cross-organization access and principal privilege escalation.
- **Explicit PostgreSQL Persistence Failure Propagation (`PS-008`) & Honest OAuth Status (`PS-003`)**: Removed silent `let _ = pg.upsert_task(...)` error swallowing in `apps/api` (now returns HTTP `503 Service Unavailable` when Team/Postgres writes fail), and clarified GitHub OAuth status as `authorize_url_only` in `/api/auth/providers`.

## [1.5.1] — P0/P1 Security Hardening & Production Reliability
- **PolicyEngine Security Hardening (`crates/ptechstack-policy`)**:
  - Blocked arbitrary `ActionKind::RunCommand` for read-only roles/reviewers; added strictly allowlisted `ActionKind::RunReadOnlyCheck` for safe verification commands (`cargo test`, `git diff`, `pytest`, etc.).
  - Replaced naive substring denylists with tokenized shell-free parsing (`parse_command_tokens`), unconditional shell wrapper & metacharacter blocking (`sh`, `bash`, `cmd`, `powershell`, `;`, `&&`, `||`, `|`, `$(`, backticks), structured `rm -rf` / `git push --force` detection, and strict executable allowlists (`with_command_allowlist`).
  - Added `evaluate_in_workspace` with `fs::canonicalize` symlink-escape containment, parent-traversal rejection, and case-insensitive protected path matching + cross-app conformance test (`crates/ptechstack-policy/tests/conformance_policy.rs`).
- **API Authentication & JWT Hardening (`apps/api/src/auth.rs`, `lib.rs`, `main.rs`)**:
  - Added `DeploymentMode::{Development, Production}` (`PTECHSTACK_ENV=production`); `requires_auth()` now fails closed whenever `GITHUB_OAUTH_CLIENT_ID`, `api_token`, `oidc_hmac_secret`, or Production mode is active.
  - Refuses startup in Production without valid authentication or OIDC `iss`/`aud`, and ignores client-supplied `X-Ptechstack-Role` header in Production.
  - Enforced mandatory JWT `exp` claim plus `nbf` and `iat` checks with bounded 60s clock skew.
- **Storage Split-Brain Prevention & Worker Queue Reliability (`apps/api/src/main.rs`, `workers.rs`, `apps/worker/src/lib.rs`)**:
  - Added explicit `PTECHSTACK_STORAGE_MODE=team|local` — Team/Production mode fails startup instead of silently falling back to local files if PostgreSQL is unreachable.
  - Hardened `WorkerStore` with atomic mutex locking, temp-file atomic rename writes, monotonic `fencing_token`, lease expiration & automatic reclamation, `POST /api/workers/jobs/{id}/heartbeat`, `idempotency_key` deduplication, retry ceilings, and `DeadLetter` queue.
  - Removed `sh -c` / `cmd /C` shell spawning in `ptechstack-worker` in favor of direct `Command::new(exe).args(args)` execution after policy validation.

## [1.5.0] — Ecosystem Specification v1.0, Universal Contracts, Ed25519 Publisher Signing & 3-OS CI
- **Ptechstack Ecosystem Specification v1.0 ([`docs/SPECIFICATION.md`](docs/SPECIFICATION.md)) & Updated [`docs/architecture.md`](docs/architecture.md)**: Formal technical constitution covering One Core, Universal Standards, Adapter Architecture, MCP Contracts, Security/Trust Model, and Compatibility Policy (archived original v0.1 blueprint to `docs/archive/`).
- **Complete Universal Contracts Schema Suite (`schemas/` + `tests/conformance/validate-schemas.mjs`)**: Added 5 missing Draft 2020-12 JSON Schemas (`adapter-manifest`, `pack-manifest`, `policy`, `evaluation`, `handoff-packet`) bringing total normative schemas to **9**, plus automated single-source version synchronization (`scripts/sync-version.mjs`).
- **Asymmetric Ed25519 Publisher Signing (`ptechstack keygen`, `sign --private-key`, `verify-pack --public-key`)**: Pure-Rust `ed25519-dalek` asymmetric keypair generation and verification so public Marketplace publishers sign with a private key and users verify offline with a public key (full backward compatibility with team HMAC-SHA256).
- **Marketplace Index v1.1.0 Trust Metadata**: Added pack `version`, `ptechstack_compat`, `dependencies`, `publisher_public_key`, and `deprecated` fields across `marketplace/index.json`, `index.schema.json`, and `ptechstack-registry`.
- **3-OS Multi-Platform CI Matrix**: Upgraded `.github/workflows/ci.yml` to run Rust workspace tests across `ubuntu-latest`, `macos-latest`, and `windows-latest`, plus Ed25519, HMAC, import, custom adapter, and handoff E2E checks.

## [1.4.0] — Open Ecosystem, True One Core & Community-First Registry
- **Open Community Marketplace Index (`marketplace/index.json` + `ptechstack marketplace`)**: Replaced hardcoded Rust/JS pack catalogs with a single schema-validated open registry index (`marketplace/index.json` + `.ptechstack/marketplace.json` workspace overrides) consumed uniformly by CLI (`ptechstack marketplace [query]`), Axum Team API (`GET /api/marketplace`), and Web Dashboard — with automated PR validation (`tests/conformance/validate-marketplace.mjs`).
- **Pluggable Declarative Custom Adapters (`.ptechstack/adapters/*.yaml` + `ptechstack adapters`)**: External contributors can add support for any AI coding tool (e.g., Cline, Roo Code, Aider, Zed, Amazon Q) using a safe YAML manifest without forking Rust core — ships with ready-to-use `examples/custom-adapters/cline.yaml` and `aider.yaml`, path-traversal protection, and automatic discovery during `ptechstack sync --compact`.
- **True One Core Consolidation**: Added native pure-Rust HTTP transport directly to `ptechstack mcp --http --port 8787` (`GET /health`, `GET /.well-known/mcp.json`, `POST /mcp`), and brought VS Code extension, JetBrains plugin, Web Dashboard, and Node MCP to full **7+ AI adapter** parity.
- **Open Governance & Official GitHub Action (`action.yml`)**: Added [`GOVERNANCE.md`](GOVERNANCE.md), [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md), and reusable GitHub Action (`TranNhatPhi/ptechstack@v1.4.0`) that enforces token budgets & eval gates and posts live summary comments on Pull Requests.

## [1.3.0] — Cross-AI Handoff Packets & Pinned Commit SHA (`ptechstack handoff`)
- **Pinned Commit SHA (`TaskContract.pinned_commit_sha`)**: Automatically captures `git rev-parse HEAD` when creating tasks across CLI, MCP, and Axum API so parallel worktrees and cross-AI reviews stay anchored to an exact commit.
- **`ptechstack handoff --task <ID> --from claude-code --to gemini-cli`**: Generates a typed, token-bounded handoff packet (`goal`, `pinned_commit_sha`, `current_branch`, `changed_files_summary`, `tests_passed`, `review_verdict`, `next_action`) and persists `.ptechstack/runs/<ID>-handoff.{json,md}`.
- **8th MCP Tool (`ptechstack.get_handoff_packet`) & Axum Endpoint (`GET /api/tasks/{id}/handoff`)**: Pull structured cross-tool coordination state on demand over MCP or REST without paying for chat transcript history.

## [1.2.0] — 7 AI Coding Platforms (Cursor, GitHub Copilot & Windsurf Adapters)
- **Cursor Adapter (`--target cursor`)**: Generates `.cursor/rules/ptechstack-core.mdc` (`alwaysApply: true`) + lazy-loaded per-skill `.cursor/rules/<skill>.mdc` (`alwaysApply: false` Agent-Requested rules).
- **GitHub Copilot Adapter (`--target copilot`)**: Generates `.github/copilot-instructions.md` + modular `.github/instructions/<skill>.instructions.md`.
- **Windsurf Adapter (`--target windsurf`)**: Generates `.windsurf/rules/ptechstack-core.md` (`trigger: always_on`) + lazy-loaded `.windsurf/rules/<skill>.md` (`trigger: model_decision`).
- Updated `BudgetAnalyzer`, `EvaluationEngine`, `ptechstack doctor`, Web Dashboard, and Landing Page to cover all **7 AI coding platforms**.

## [1.1.0] — Instant Monolithic Rule Importer (`ptechstack import`)
- **1-Command Monolithic Rules Importer (`ptechstack import <FILE>`)**: Automatically splits any bloated `CLAUDE.md`, `GEMINI.md`, `AGENTS.md`, or `.cursorrules` file into lazy-loaded `SKILL.md` skills, preserves top-level repo invariants, creates a safety backup (`.ptechstack/backups/<file>.bak`), compiles compact Progressive Disclosure indexes across all 4 AI adapters, and prints a real **Before vs. After token savings report**.
- Supports `--dry-run` (zero-write preview), `--no-sync` (extract only), and `--json` output for scripts/CI.

## [1.0.1] — NPM / `npx` Distribution & Short Pack Aliases
- **Zero-Dependency NPM CLI Package (`packages/npm-cli/` → `ptechstack`)**: Install globally via `npm install -g ptechstack` or run directly with `npx ptechstack doctor --fix` / `npx -y ptechstack mcp`. Automatically downloads and SHA-256 verifies all 3 prebuilt native Rust binaries (`ptechstack`, `ptechstack-api`, `ptechstack-worker`) for Windows, macOS (arm64/x64), and Linux.
- **Short Pack Aliases & `add` Command**: Added `ptechstack add` (alias for `install`) plus short aliases (`core`, `claude`, `nextjs`, `python-ai`, `rust`, `template`) so installing stacks is as simple as `ptechstack add claude`.
- **Automated NPM Release Workflow**: Added `publish-npm` job to `.github/workflows/release.yml` (publishes automatically on `v*` tags when `NPM_TOKEN` secret is set).

## [1.0.0] — General Availability (GA)
- **Cryptographic Community Pack Signing (`ptechstack sign` & `ptechstack verify-pack`)**: Pure-Rust Merkle SHA-256 file manifest + HMAC-SHA256 cryptographic signature (`ptechstack-pack.sig.json`) with tamper, missing-file, and injected-file detection.
- **Production Kubernetes Helm Chart (`deploy/helm/ptechstack/`)**: Complete Helm v2 chart deploying PostgreSQL 16 StatefulSet, Axum Team API + HPA, Remote Cloud Workers + HPA, HTTP MCP Server, 7-screen Web Dashboard, non-root `securityContext`, `/health` probes, and unified Ingress routing (`/api`, `/mcp`, `/`).
- **JetBrains IDE Plugin (`extensions/jetbrains/`)**: Native Kotlin plugin for IntelliJ IDEA, WebStorm, PyCharm, RustRover, and GoLand with live Status Bar token budget widget, Workspace Tool Window, and 4 `Tools → Ptechstack` actions.
- **Zero-Dependency Verifiers**: Added CI verification for the Helm Chart (`deploy/helm/verify-chart.mjs`), JetBrains Plugin (`extensions/jetbrains/test.mjs`), and signed pack smoke-tests.

## [0.9.0]
- Pure-Rust **Remote Cloud Worker (`apps/worker` / `ptechstack-worker`)** with hard `PolicyEngine` command guardrails and end-to-end Job Queue API in `apps/api`.
- Zero-dependency **VS Code / Cursor / Windsurf Extension (`extensions/vscode/`)**.
- **7th Web Dashboard Screen (`Marketplace & Workers`)** with 1-click community pack installation and live remote worker monitoring.
- Triple cross-platform binary releases (`ptechstack`, `ptechstack-api`, `ptechstack-worker`).

## [0.8.0]
- Live **PostgreSQL 16 persistence** (`tokio-postgres`) in `apps/api`.
- **OIDC JWT (HS256) & GitHub OAuth SSO** with org/group RBAC mapping (`/api/auth/providers`, `/api/auth/whoami`).
- **`ptechstack doctor --fix`** one-command workspace optimizer toward Grade A (100/100).
- `Dockerfile.api`, dual binary releases, and Node 24 native GitHub Actions.

## [0.7.0]
- Pure-Rust **Axum 0.8 Team REST API (`apps/api`)**, production PostgreSQL schema (`migrations/001_initial_schema.sql`), self-hosted `docker-compose.yml`, and **OpenTelemetry OTLP/JSON exporter (`ptechstack telemetry`)**.

## [0.6.0]
- **4-Dimension Evaluation Benchmark Engine (`crates/ptechstack-eval`, `ptechstack eval --min-score`)**, **5-Role RBAC (`ptechstack rbac`)**, and **OTel execution traces & audit logs (`ptechstack audit`)**.

## [0.5.0]
- Zero-dependency **Local-First Web Dashboard & REST API (`apps/dashboard/`)** with Overview, Task Monitor & 1-Click Approval, Skill Registry, Workflow Explorer, and Token Budget Analytics.

## [0.4.0]
- Built-in **Rust stdio MCP Server (`ptechstack mcp`)** + zero-dependency **Dual-Transport HTTP/stdio MCP Server** (`adapters/chatgpt/mcp-server/`) exposing 7 tools.
- Live **GitHub Pages Landing Site & Token Savings Calculator** (`https://trannhatphi.github.io/ptechstack`).

## [0.1.0 – 0.3.0]
- Universal Skill Format (`SKILL.md`), pure-Rust Core/Policy/Registry/Workflow/Adapters crates, **Progressive Disclosure Token Optimization (~88.6% measured always-on savings)**, `ptechstack budget`, `ptechstack context-pack`, Git worktree isolation, independent cross-provider review, and 5 official community packs.
