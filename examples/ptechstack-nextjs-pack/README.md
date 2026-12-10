# Ptechstack — Next.js & TypeScript Pack

[![Validate Pack](https://github.com/TranNhatPhi/ptechstack-nextjs-pack/actions/workflows/validate.yml/badge.svg)](https://github.com/TranNhatPhi/ptechstack-nextjs-pack/actions/workflows/validate.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Official Frontend & Next.js App Router skill pack for **[Ptechstack](https://github.com/TranNhatPhi/ptechstack)** — works seamlessly across **Claude Code**, **Gemini CLI**, **Codex**, and **ChatGPT Web** with Progressive Disclosure token optimization.

## Install

```bash
ptechstack init
ptechstack install github:TranNhatPhi/ptechstack --subdir registry
ptechstack install github:TranNhatPhi/ptechstack-nextjs-pack
ptechstack sync --compact
ptechstack budget
```

## Included Contents

- **Skills**: `nextjs-app-router` (`RW`), `frontend-perf-a11y-review` (`RO`)
- **Workflow**: `nextjs-feature` (implements + independent perf/a11y review + evidence gate)
- **Policy**: `nextjs-frontend-safety` (protects `.env*`, blocks unapproved `vercel --prod` & force pushes)
