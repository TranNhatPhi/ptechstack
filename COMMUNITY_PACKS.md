# Community Pstack Packs Directory

Universal Pstack lets anyone create, version, and share their own library of skills, workflows, and policies as a standard GitHub repository (`pstack-pack.yaml`) — installable in one command:

```bash
pstack install github:<owner>/<repo>
pstack sync
```

## Official & Example Packs

| Pack | Category | Description | Install Command |
| --- | --- | --- | --- |
| **Core Registry** | Core | 5 foundational skills (`codebase-investigation`, `architect`, `tdd`, `code-review`, `verification`), 5 workflows, and baseline safety policy | Bundled in `registry/` |
| **Community Pack Template** | Template | Starter repository blueprint to publish your own library | `examples/community-pack-template` |
| **Pstack + Claude Pack (Example)** | Provider Extension | Demonstrates how to package Claude Code-focused workflows, subagent templates, and skills while preserving cross-AI compatibility | `examples/pstack-claude-pack` |

## Submit Your Pack

Built a pack for Rust, Python AI, Security Auditing, Kubernetes, Claude Code power workflows, or your engineering team?

1. Ensure your repo has a valid `pstack-pack.yaml` at root and passes `pstack validate --registry .`.
2. Add your pack to the table below via Pull Request.

| Pack | Author | Category | Adapters | Install Command |
| --- | --- | --- | --- | --- |
| _Your pack here!_ | `@you` | `language-stack` / `provider-extension` / `security` | All | `pstack install github:<you>/<pack>` |
