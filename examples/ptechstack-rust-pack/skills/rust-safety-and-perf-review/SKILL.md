---
name: rust-safety-and-perf-review
version: 0.1.0
description: Independent read-only Rust code review auditing panic surfaces, unsafe invariants, async lock hazards, allocations, and Clippy cleanliness.
category: review
read_only: true
allowed_tools:
  - read_file
  - grep_search
  - git_diff
tags:
  - rust
  - safety
  - performance
  - read-only
---

# Objective

Catch panic paths, unsound `unsafe` usage, async deadlocks, and unnecessary allocations during independent read-only review.

# Process

1. Scan diffs for `.unwrap()`, `.expect()`, unchecked slice indexing, and integer overflow risks.
2. Audit every `unsafe` block and verify its `// SAFETY:` invariants hold under all callers.
3. Inspect `async` functions for blocking calls, lock guards held across `.await`, or unbounded channels/tasks.
4. Check for avoidable `.clone()` in hot loops and missing error-path tests.
5. Emit structured findings with `file:line`, severity, and exact Rust remediation.

# Constraints

- Strictly read-only: never edit files during review.
