---
name: security-audit
version: 0.1.0
description: Perform a focused read-only application security audit covering secrets, injection surfaces, auth boundaries, and dependency risk.
category: review
read_only: true
allowed_tools:
  - read_file
  - grep_search
tags:
  - security
  - audit
  - read-only
---

# Objective

Identify concrete security vulnerabilities before code is merged or released.

# Process

1. Scan modified files for hardcoded secrets, tokens, or unencrypted credentials.
2. Trace untrusted inputs into shell commands, SQL queries, file paths, and deserializers.
3. Verify authorization checks on all new or modified endpoints and actions.
4. Confirm sensitive errors and stack traces are not leaked to external callers.

# Constraints

- Read-only audit: report concrete findings and remediation diffs without mutating files.
