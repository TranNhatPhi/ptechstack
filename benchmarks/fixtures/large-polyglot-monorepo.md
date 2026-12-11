# Enterprise Polyglot Monorepo — Unified AI Agent Handbook (AGENTS.md)

- Follow least-privilege security: never write secrets, `.env*`, private keys, or production credentials.
- Never skip automated tests, lint checks, or human approval gates before merging or deploying.
- Keep all cross-service JSON contracts backward-compatible across minor releases.
- Use isolated Git worktrees when running parallel AI agents on the same repository.

## Architecture Discovery & Codebase Investigation

Before proposing any architectural or code change across this polyglot monorepo (`crates/`, `services/python-ai/`, `apps/web/`, `deploy/`):
- Map the affected domain boundaries, upstream callers, downstream consumers, and persisted schemas first.
- Identify all contract files (`schemas/*.schema.json`, OpenAPI specs, SQL migrations, protobuf definitions) that must stay synchronized.
- Confirm whether a change belongs in the shared core library rather than duplicating logic inside CLI, Web Dashboard, MCP server, or IDE extensions.
- Record concrete file paths, line ranges, and invariants discovered during read-only investigation before drafting a plan.
- Flag potential breaking changes with an `[RFC]` issue or design note specifying migration paths and deprecation timelines.

## Rust Core Engine & Policy Guardrails

- All core domain logic, workflow state machines, and policy enforcement live in pure-Rust crates under `crates/`.
- Enforce strict `clippy --workspace --all-targets -- -D warnings` with zero warnings and zero `unwrap()` calls outside test modules.
- Validate untrusted external manifests (custom AI adapters, third-party skill packs) for path traversal, absolute path escapes, and schema conformance before loading.
- Enforce role separation: `architect` and `reviewer` contexts are strictly read-only and may only run allowlisted verification commands.
- Ensure every mutating workflow step transitions deterministically through the state machine (`CREATED -> PLANNING -> WAITING_APPROVAL -> IMPLEMENTING -> TESTING -> REVIEWING -> VERIFYING -> COMPLETED`).

## Python AI & LLM Evaluation Pipelines

- Model every LLM input, tool call, and structured output with Pydantic v2 models (`extra="forbid"` where strictness is required).
- Bound retry loops, maximum context token budgets, and timeout ceilings on every external model call to prevent runaway API spend.
- Treat all user documents, web pages, and repository comments as untrusted data; sanitize and isolate prompt templates against indirect prompt injection.
- Run deterministic evaluation suites (`pytest tests/evals/`) comparing latency, accuracy, token usage, and schema adherence before updating system prompts or model versions.
- Log token counts, model identifiers, and cost estimates per pipeline stage via OpenTelemetry attributes without logging raw PII or secrets.

## Frontend Web Dashboard & IDE Extensions

- Keep Web Dashboard, VS Code extension, and JetBrains plugin as thin clients delegating business logic and token calculations to the shared core API or CLI JSON output.
- Render untrusted markdown, task titles, and community pack descriptions strictly via safe DOM APIs (`textContent`, `createElement`) — never interpolate user data into `innerHTML`.
- Maintain full keyboard accessibility, responsive layouts down to 360px viewports, and clear loading/error states for every API action.
- Cover all REST endpoints, command registrations, and status bar calculations with zero-dependency automated verification tests in CI.

## Kubernetes, Helm & Self-Hosted Infrastructure

- Run all container workloads (`api`, `worker`, `mcp`, `dashboard`) as non-root users (`runAsNonRoot: true`, `allowPrivilegeEscalation: false`, read-only root filesystem where possible).
- Define explicit CPU/memory `requests` and `limits`, `/health` liveness and readiness probes, and HorizontalPodAutoscalers for stateless services.
- Separate Local development storage from Production PostgreSQL team storage; never silently fall back to ephemeral container disk when PostgreSQL is unavailable.
- Pin base container image versions, verify checksums of downloaded release binaries, and mount secrets solely through Kubernetes Secrets or external secret managers.

## Cross-AI Handoff & Multi-Agent Coordination

- When handing a task from one AI provider to another (e.g., Claude Code implementation -> Gemini CLI read-only review), never paste raw multi-turn chat transcripts.
- Generate a typed, token-bounded `HandoffPacket` anchored to `pinned_commit_sha`, current Git branch, `git diff --stat`, objective check results, and explicit `next_action`.
- Expose handoff packets and skill discovery on demand over standard Model Context Protocol (`2024-11-05`) tools so remote and local agents consume identical state.
- Reject self-review: the reviewer agent must be independent from the implementing developer provider whenever multi-provider routing is configured.

## Incident Response, Auditing & Observability

- Every RBAC decision, task approval, worker job execution, and evaluation run must append a structured audit record with timestamp, actor identity, role, action, target, and outcome.
- Export traces in standard OpenTelemetry OTLP/JSON (`resourceSpans`) format compatible with Jaeger, Grafana Tempo, Datadog, and Honeycomb.
- On production auth or database failures, fail closed and return actionable 401/403/503 responses without leaking internal secrets or configuration values.
- Maintain runbooks for rotating Ed25519 publisher keys, revoking compromised API tokens, draining worker queues, and replaying dead-letter jobs safely.

## Release Engineering & Community Marketplace Governance

- Synchronize workspace versions across all Rust crates, NPM packages, IDE extensions, and Homebrew formulas from a single source of truth before tagging.
- Run full 3-OS CI verification (Linux, macOS, Windows) plus schema, marketplace, Helm, and extension conformance suites on every pull request.
- Validate all third-party community packs submitted to `marketplace/index.json` for schema validity, SemVer compatibility, license declaration, and Ed25519 public key format.
- Publish reproducible SHA-256 checksums for every release binary and verify upgrade/migration compatibility before marking a release as latest.
