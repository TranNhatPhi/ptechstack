---
name: codebase-investigation
version: 1.0.0
description: Explore a repository systematically to map architecture, entry points, dependencies, and constraints before planning or editing code.
category: discovery
read_only: true
allowed_tools:
  - read_file
  - list_dir
  - grep_search
tags:
  - discovery
  - analysis
  - read-only
---

# Objective

Build an accurate, evidence-backed map of the relevant codebase areas before proposing designs or writing code.

# Process

1. Identify repository layout, build tools, test commands, and configuration files.
2. Locate entry points and modules related to the task contract.
3. Trace data flow, control flow, and external dependencies.
4. Record existing conventions, error-handling patterns, and test patterns.
5. Summarize concrete findings with exact file paths and line ranges.

# Constraints

- Do not modify any files during investigation.
- Cite every architectural claim with a verified file path.
- Call out unknowns, ambiguities, and risks explicitly.
