# Ptechstack — Architecture Blueprint (v0.1 — Historical Archive)

> **Archived Historical Document**: This was the initial v0.1 MVP architecture blueprint. For the current v1.5 ecosystem architecture and normative contracts, see [`../architecture.md`](../architecture.md) and [`../SPECIFICATION.md`](../SPECIFICATION.md).

## Original v0.1 Locked Decisions
- **Distribution Model**: Hybrid (Local-first MVP → Cloud Registry/Team later)
- **Execution Environment**: Local machine first (provider/executor interfaces ready for remote sandboxes)
- **Core Stack**: Rust Core & CLI + TypeScript Schemas/SDK/Dashboard
- **Initial Scope**: 4 core crates (`core`, `policy`, `registry`, `workflow`), 4 adapters (Claude Code, Gemini CLI, Codex, ChatGPT Web), 5 built-in skills and workflows.
