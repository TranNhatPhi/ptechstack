# Ptechstack — Python AI & LLM Engineering Pack

[![Validate Pack](https://github.com/TranNhatPhi/ptechstack-python-ai-pack/actions/workflows/validate.yml/badge.svg)](https://github.com/TranNhatPhi/ptechstack-python-ai-pack/actions/workflows/validate.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Official Python AI & LLM pipeline skill pack for **[Ptechstack](https://github.com/TranNhatPhi/ptechstack)** — portable across **Claude Code**, **Gemini CLI**, **Codex**, and **ChatGPT Web**.

## Install

```bash
ptechstack init
ptechstack install github:TranNhatPhi/ptechstack --subdir registry
ptechstack install github:TranNhatPhi/ptechstack-python-ai-pack
ptechstack sync --compact
ptechstack budget
```

## Included Contents

- **Skills**: `python-llm-pipeline` (`RW`), `ai-eval-and-cost-review` (`RO`)
- **Workflow**: `python-ai-delivery` (Pydantic contracts, bounded token/retry loops, offline pytest + cost/safety audit)
- **Policy**: `python-ai-safety` (protects `.env*` and `credentials*.json`, blocks unsafe operations)
