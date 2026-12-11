# Rust Backend Platform — Monolithic CLAUDE.md

- Zero `unwrap()` or `expect()` in production library and API handler paths.
- Never expose internal SQL errors, stack traces, or credentials in HTTP responses.
- Every crate must compile with zero warnings under `cargo clippy --workspace --all-targets -- -D warnings`.
- All public API endpoints must enforce authentication and RBAC before reading or mutating workspace state.

## Idiomatic Rust Error Handling & Domain Design

- Define structured domain errors with `thiserror::Error` inside core crates and reserve `anyhow::Result` strictly for top-level binary entrypoints.
- Make illegal states unrepresentable using enums and newtypes (`TaskId`, `WorkspaceRole`, `DeploymentMode`) rather than loosely typed strings or booleans.
- Avoid `clone()` in hot loops; borrow slices (`&str`, `&[T]`) at function boundaries and return owned values only when ownership transfers across threads or async tasks.
- Keep all core crates pure Rust with zero OpenSSL or C system library dependencies so cross-compilation across Linux, macOS (arm64/x64), and Windows stays deterministic.
- Document every `unsafe` block with a `// SAFETY:` proof covering pointer validity, aliasing, alignment, and lifetime invariants — prefer safe abstractions first.

## Async Tokio & Axum REST API Standards

- Never perform blocking filesystem or synchronous network I/O directly inside an async Tokio runtime worker without bounded scope or `spawn_blocking`.
- Guard shared in-memory state with minimal critical sections; never hold a `std::sync::MutexGuard` across an `.await` point.
- Validate all path parameters, query parameters, and JSON payloads with strict size limits and character whitelists before hitting storage.
- Enforce explicit `DeploymentMode::Production` startup checks: refuse to boot if authentication tokens/OIDC issuer/audience or required PostgreSQL connections are missing.
- Emit structured OpenTelemetry spans (`trace_id`, `span_id`, `duration_ms`, `status`) and append-only audit events for every mutating endpoint.

## PostgreSQL Migrations & Concurrency Safety

- All schema changes live in numbered, idempotent SQL migration files under `migrations/` and must support rolling upgrades.
- Use parameterized queries exclusively (`$1`, `$2`); never interpolate user input into SQL strings.
- For distributed job queues and workers, enforce atomic claiming, monotonic fencing tokens, lease expiration with heartbeat renewal, idempotency keys, and dead-letter queues after max retries.
- Never silently fall back from PostgreSQL to local file storage in Team or Production mode; fail fast to prevent split-brain state divergence.

## Security Audit & Supply-Chain Verification

- Enforce read-only boundaries at the policy engine layer: read-only roles may inspect files and run allowlisted verification checks, never write files or execute arbitrary shell commands.
- Parse command executables and arguments directly without invoking `sh -c` or `cmd /C`; block shell chaining metacharacters (`;`, `&&`, `||`, `|`, `$(`, backticks) and privilege escalation wrappers.
- Canonicalize all filesystem paths against `project_root` (including nonexistent target tails) to block `..` traversal and symbolic link escapes.
- Sign public community packages using asymmetric Ed25519 keys over sorted Merkle SHA-256 file manifests so downstream consumers verify publisher identity offline with public keys only.

## Verification, Testing & Release Gates

- Write deterministic unit tests using isolated `tempfile::tempdir()` workspaces; never mutate the developer's repository during tests.
- Run the full Rust workspace test suite across Ubuntu, macOS, and Windows in CI before cutting any release tag.
- Verify release binaries with published `checksums-sha256.txt` and keep workspace versions synchronized across Cargo, NPM, IDE extensions, and Homebrew formulas.
- Require recorded objective test evidence and independent cross-provider review before transitioning any task to `COMPLETED`.
