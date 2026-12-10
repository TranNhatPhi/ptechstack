---
name: claude-subagent-review
version: 0.1.0
description: Coordinate an independent read-only subagent pass focused on regression risks, hidden coupling, and missing edge-case tests.
category: review
read_only: true
allowed_tools:
  - read_file
  - grep_search
  - git_diff
tags:
  - claude-code
  - subagent
  - code-review
---

# Objective

Run an isolated, read-only second-opinion review pass (designed for Claude Code subagents and portable to Gemini CLI / Codex reviewers).

# Process

1. Inspect only the diff and directly impacted call sites without carrying prior author assumptions.
2. Check boundary conditions, error propagation, concurrency hazards, and API backward compatibility.
3. Cross-check every acceptance criterion against concrete unit/integration test assertions.
4. Emit a structured verdict (`approved`, `needs_revision`, or `blocked`) with file and line citations.

# Constraints

- Strictly read-only: never edit source files during this pass.
- Flag speculative concerns separately from verified defects.
