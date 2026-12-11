# Ptechstack Open Governance & Architecture Principles

Ptechstack is governed as an **open, provider-neutral engineering workflow ecosystem** under the MIT License.

## 1. The Four Core Principles

1. **One Core**: CLI (`ptechstack`), Team API (`ptechstack-api`), Remote Worker (`ptechstack-worker`), Rust MCP server (`ptechstack mcp [--http]`), and thin IDE/Web clients share one pure-Rust core engine (`crates/ptechstack-*`) and one open registry schema.
2. **Open Ecosystem**: External developers can build, sign, and distribute **Skills**, **Workflows**, **Safety Policies**, **Community Packs**, and **Declarative Custom AI Adapters** (`.ptechstack/adapters/<id>.yaml`) without forking the core repository.
3. **Interoperability**: Zero vendor lock-in. Ptechstack compiles natively to 7+ AI coding platforms (Claude Code, Gemini CLI, OpenAI Codex, ChatGPT Web, Cursor, GitHub Copilot, Windsurf + Custom Adapters), supports standard MCP (`2024-11-05`), OpenTelemetry OTLP/JSON, and typed cross-AI handoff packets (`pinned_commit_sha`).
4. **Community First**: The Open Marketplace Index (`marketplace/index.json`) is a public, schema-validated catalog open to all contributors via Pull Request. Official and community packs share the same installation, signing, and discovery pipeline.

## 2. Roles & Responsibilities

- **Contributors**: Anyone opening issues, PRs, RFCs, community packs (`marketplace/index.json`), or custom adapters.
- **Pack Maintainers**: Authors of external repositories listed in `marketplace/index.json`. They retain full ownership of their repos and can sign releases with `ptechstack sign`.
- **Core Maintainers**: Responsible for reviewing PRs, maintaining CI/release hygiene, safeguarding backward compatibility, and stewarding the RFC process.

## 3. RFC Process for Breaking / Core Changes

Any change that modifies:
- Universal Skill Format (`packages/skill-schema/skill.schema.json`),
- Workflow / TaskContract schema (`packages/workflow-schema/`),
- MCP tool signatures (`crates/ptechstack-mcp`), or
- Marketplace Index schema (`marketplace/index.schema.json`)

MUST start with a GitHub Discussion or Issue prefixed with `[RFC]` stating:
1. Motivation & ecosystem impact
2. Backward-compatibility & migration plan
3. Reference test cases

## 4. Compatibility & Deprecation Policy (SemVer)

- **MAJOR (`v2.0.0`)**: Breaking schema or CLI flag changes (announced at least one minor release ahead with deprecation notices).
- **MINOR (`v1.x.0`)**: Backward-compatible features, new built-in adapters, new MCP tools, new optional schema fields (`#[serde(default)]`).
- **PATCH (`v1.x.y`)**: Bug fixes, security patches, and documentation improvements.

## 5. Community Marketplace Review SLA

Pull requests adding a new pack to [`marketplace/index.json`](marketplace/index.json):
1. Are automatically validated by CI (`node tests/conformance/validate-marketplace.mjs`).
2. Must specify a valid open-source license, clear description, author handle, and valid `github:` / `https://` source.
3. Are reviewed for safety (no secret exfiltration or destructive default commands) and merged without commercial gatekeeping.
