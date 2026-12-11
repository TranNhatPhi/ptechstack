# Community Ptechstack Packs Directory

Ptechstack lets anyone create, version, and share their own library of skills, workflows, and policies as a standard GitHub repository (`ptechstack-pack.yaml`) — installable in one command:

```bash
ptechstack install github:<owner>/<repo>
ptechstack sync
```

## Official & Example Packs

| Pack | Category | Description | Install Command |
| --- | --- | --- | --- |
| **Core Registry** | Core | 5 foundational skills (`codebase-investigation`, `architect`, `tdd`, `code-review`, `verification`), 5 workflows, and baseline safety policy | `ptechstack install github:TranNhatPhi/ptechstack --subdir registry` |
| **Ptechstack + Claude Code Pack** | Provider Extension | Independent subagent review, security auditing, and strict read-only guardrails (portable to all 4 adapters) | `ptechstack install github:TranNhatPhi/ptechstack-claude-pack` |
| **Next.js & TypeScript Pack** | Frontend Stack | Next.js App Router, Server/Client Component boundaries, TypeScript strictness, and perf/a11y review | `ptechstack install github:TranNhatPhi/ptechstack-nextjs-pack` |
| **Python AI & LLM Pack** | AI / ML Stack | Eval-driven Python LLM pipelines, Pydantic schemas, bounded token/retry loops, and cost/safety review | `ptechstack install github:TranNhatPhi/ptechstack-python-ai-pack` |
| **Rust Backend & Systems Pack** | Backend Stack | Idiomatic zero-unwrap Rust, async safety, `unsafe` invariant audits, and `cargo test` + `clippy` gates | `ptechstack install github:TranNhatPhi/ptechstack-rust-pack` |
| **Community Pack Template** | Template | Forkable starter GitHub repository template (`ptechstack-pack-template`) to publish your own library | `ptechstack install github:TranNhatPhi/ptechstack-pack-template` |

## Submit Your Pack (Open Community Registry)

Built a pack or custom AI adapter for Rust, Python AI, Go, Security Auditing, Kubernetes, Cline, Aider, or your engineering team?

1. Ensure your repo has a valid `ptechstack-pack.yaml` at root and passes `ptechstack validate --registry .` (optionally sign with `ptechstack sign`).
2. Add your pack entry to **[`marketplace/index.json`](marketplace/index.json)** via Pull Request (validated automatically by `node tests/conformance/validate-marketplace.mjs`). Once merged, your pack automatically appears in `ptechstack marketplace`, the Axum Team API, and the Web Dashboard!
3. Optionally list it in the table below:

| Pack | Author | Category | Adapters | Install Command |
| --- | --- | --- | --- | --- |
| _Your pack here!_ | `@you` | `language-stack` / `provider-extension` / `security` | All | `ptechstack install github:<you>/<pack>` |
