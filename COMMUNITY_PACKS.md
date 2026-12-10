# Community Pstack Packs Directory

Universal Pstack lets anyone create, version, and share their own library of skills, workflows, and policies as a standard GitHub repository (`pstack-pack.yaml`) — installable in one command:

```bash
pstack install github:<owner>/<repo>
pstack sync
```

## Official & Example Packs

| Pack | Category | Description | Install Command |
| --- | --- | --- | --- |
| **Core Registry** | Core | 5 foundational skills (`codebase-investigation`, `architect`, `tdd`, `code-review`, `verification`), 5 workflows, and baseline safety policy | `pstack install github:TranNhatPhi/universal-pstack --subdir registry` |
| **Pstack + Claude Code Pack** | Provider Extension | Independent subagent review, security auditing, and strict read-only guardrails (portable to all 4 adapters) | `pstack install github:TranNhatPhi/pstack-claude-pack` |
| **Community Pack Template** | Template | Forkable starter GitHub repository template (`pstack-pack-template`) to publish your own library | `pstack install github:TranNhatPhi/pstack-pack-template` |

## Submit Your Pack

Built a pack for Rust, Python AI, Security Auditing, Kubernetes, Claude Code power workflows, or your engineering team?

1. Ensure your repo has a valid `pstack-pack.yaml` at root and passes `pstack validate --registry .`.
2. Add your pack to the table below via Pull Request.

| Pack | Author | Category | Adapters | Install Command |
| --- | --- | --- | --- | --- |
| _Your pack here!_ | `@you` | `language-stack` / `provider-extension` / `security` | All | `pstack install github:<you>/<pack>` |
