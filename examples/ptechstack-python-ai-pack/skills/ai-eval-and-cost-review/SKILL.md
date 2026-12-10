---
name: ai-eval-and-cost-review
version: 0.1.0
description: Independent read-only audit of Python AI code for prompt injection surfaces, runaway token loops, missing evals, and PII leakage.
category: review
read_only: true
allowed_tools:
  - read_file
  - grep_search
  - git_diff
tags:
  - python
  - ai-safety
  - token-cost
  - read-only
---

# Objective

Catch silent LLM regressions, unbounded token/cost loops, prompt injection paths, and data leakage before shipping Python AI code.

# Process

1. Audit all LLM/agent call sites for missing `max_tokens`, missing timeouts, or unbounded retry/tool loops.
2. Trace untrusted user/document input into prompts, tool arguments, and dynamic execution (`eval`/`exec`/`subprocess`).
3. Verify offline unit tests and reproducible evaluation assertions exist for prompt or retrieval changes.
4. Check structured logging and error handlers to ensure API keys and user PII are never emitted.
5. Report actionable findings with `file:line`, severity, and concrete remediation steps.

# Constraints

- Strictly read-only: never modify files during review.
