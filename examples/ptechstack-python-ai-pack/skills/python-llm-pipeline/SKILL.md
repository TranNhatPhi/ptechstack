---
name: python-llm-pipeline
version: 0.1.0
description: Implement Python AI services and LLM pipelines with strict Pydantic schemas, bounded retries, deterministic tests, and token cost caps.
category: implementation
read_only: false
allowed_tools:
  - read_file
  - write_file
  - edit_file
  - run_tests
tags:
  - python
  - ai
  - llm
  - pydantic
---

# Objective

Build reliable, testable Python AI/LLM pipelines with strict typed I/O contracts, explicit timeouts/token limits, and mocked deterministic unit tests.

# Process

1. Define input/output contracts using typed Pydantic v2 models (or dataclasses) with explicit bounds.
2. Set explicit `timeout`, `max_tokens`, and bounded retry policies on every external LLM/API client call.
3. Isolate model calls behind clean interfaces so unit tests run offline with deterministic fixtures via `pytest`.
4. Run `pytest`, `ruff check`, and static type checks (`mypy`/`pyright` if configured) and record outputs as evidence.

# Constraints

- Never hardcode provider API keys (`OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY`) or log raw secrets/PII.
- Never allow unbounded agent loops without an explicit `max_steps` / `max_budget` ceiling.
