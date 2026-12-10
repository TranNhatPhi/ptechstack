# Ptechstack + Claude Code Extension Pack

[![Validate Pack](https://github.com/TranNhatPhi/ptechstack-claude-pack/actions/workflows/validate.yml/badge.svg)](https://github.com/TranNhatPhi/ptechstack-claude-pack/actions/workflows/validate.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

An official companion library for **[Ptechstack](https://github.com/TranNhatPhi/ptechstack)** tailored for **Claude Code** subagent review, security auditing, and strict read-only guardrails — while staying 100% portable to **Gemini CLI**, **Codex**, and **ChatGPT Web**.

## Install in 10 seconds

```bash
ptechstack init
ptechstack install github:TranNhatPhi/ptechstack --subdir registry
ptechstack install github:TranNhatPhi/ptechstack-claude-pack
ptechstack sync
```

## What's Included

- **Skills**
  - `claude-subagent-review` (`read_only: true`): Independent second-opinion review pass with regression & coupling checks.
  - `security-audit` (`read_only: true`): Focused application security audit before merge/release.
- **Workflows**
  - `claude-deep-review`: Two-stage read-only review + security check with mandatory `review_completed` & `evidence_recorded` gates.
- **Policies**
  - `claude-strict-review`: Protects `.env`, `secrets/**`, `.claude/settings.local.json`, and blocks `git push --force`, `git reset --hard`, `rm -rf /`.

## Create Your Own Pack

Fork this repo or run `ptechstack new-pack <your-pack-name>` and submit a PR to [`COMMUNITY_PACKS.md`](https://github.com/TranNhatPhi/ptechstack/blob/main/COMMUNITY_PACKS.md)!
