---
name: verification
version: 1.0.0
description: Run automated checks, collect objective execution evidence, and verify all completion gates before declaring a task complete.
category: verification
read_only: false
allowed_tools:
  - read_file
  - run_tests
  - run_lint
  - git_status
tags:
  - verification
  - evidence
  - quality-gate
---

# Objective

Guarantee verifiable execution: no task is marked `COMPLETED` without objective, reproducible evidence of passing checks and completed review.

# Process

1. Re-run the full relevant test suite and static checks (build, lint, typecheck).
2. Inspect `git status` and `git diff --stat` to confirm workspace cleanliness.
3. Confirm independent review verdict is `approved` with zero unresolved blocking findings.
4. Record command exit codes, summaries, and artifact checksums in the evidence report.
5. Only transition to `COMPLETED` once every `completion.require` gate is satisfied.

# Constraints

- Never fabricate or extrapolate test results from earlier runs after edits.
- If any check fails, transition the task to `NEEDS_REVISION` or `FAILED` with raw error logs.
