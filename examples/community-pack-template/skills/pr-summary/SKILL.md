---
name: pr-summary
version: 0.1.0
description: Generate a structured, evidence-backed pull request description with testing steps and risk notes.
category: review
read_only: true
allowed_tools:
  - read_file
  - git_diff
tags:
  - git
  - pull-request
  - documentation
---

# Objective

Produce a concise, verifiable Pull Request description directly from the current git diff and test evidence.

# Process

1. Inspect changed files and commit history on the current branch.
2. Summarize *why* the change was made and *what* changed.
3. Attach exact verification commands and observed pass/fail outcomes.
4. Highlight any breaking changes, migrations, or rollback steps.

# Constraints

- Do not modify files while drafting the PR summary.
- Never claim tests were run unless output evidence is attached.
