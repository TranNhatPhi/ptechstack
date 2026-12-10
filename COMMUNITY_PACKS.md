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
| **Community Pack Template** | Template | Forkable starter GitHub repository template (`ptechstack-pack-template`) to publish your own library | `ptechstack install github:TranNhatPhi/ptechstack-pack-template` |

## Submit Your Pack

Built a pack for Rust, Python AI, Security Auditing, Kubernetes, Claude Code power workflows, or your engineering team?

1. Ensure your repo has a valid `ptechstack-pack.yaml` at root and passes `ptechstack validate --registry .`.
2. Add your pack to the table below via Pull Request.

| Pack | Author | Category | Adapters | Install Command |
| --- | --- | --- | --- | --- |
| _Your pack here!_ | `@you` | `language-stack` / `provider-extension` / `security` | All | `ptechstack install github:<you>/<pack>` |
