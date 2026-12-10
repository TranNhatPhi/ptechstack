---
name: code-review
version: 1.0.0
description: Review code changes for correctness, security, maintainability, performance, and regression risks with evidence-backed findings.
category: review
read_only: true
allowed_tools:
  - read_file
  - list_dir
  - grep_search
  - git_diff
tags:
  - review
  - security
  - quality
  - read-only
---

# Objective

Perform an independent, evidence-based code review before any task can advance to verification or PR creation.

# Process

1. Inspect the full diff and all modified files.
2. Check alignment with the task contract and approved architecture plan.
3. Identify correctness bugs, edge-case failures, and regression risks.
4. Audit security boundaries (input validation, auth, secrets, injection, permissions).
5. Check performance characteristics and maintainability.
6. Verify test coverage for every changed behavior.
7. Report actionable findings with file paths, line references, severity, and concrete fixes.

# Constraints

- Do not modify code during review (read-only role).
- Do not report speculative issues as confirmed bugs.
- Separate blocking issues (`critical`/`high`) from non-blocking suggestions (`low`/`nit`).
