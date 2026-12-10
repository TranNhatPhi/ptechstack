---
name: tdd
version: 1.0.0
description: Implement features and bug fixes using test-driven development with failing tests first, minimal passing code, and clean refactoring.
category: testing
read_only: false
allowed_tools:
  - read_file
  - write_file
  - edit_file
  - run_tests
tags:
  - tdd
  - implementation
  - testing
---

# Objective

Deliver working, maintainable code backed by automated tests written before or alongside the implementation.

# Process

1. Confirm the approved plan and acceptance criteria from the task contract.
2. Write focused failing tests covering happy paths and edge cases.
3. Run the test suite to verify the new tests fail for the expected reason.
4. Implement the minimal clean change required to pass all tests.
5. Refactor for clarity while keeping all unit and integration tests green.
6. Record exact test command outputs for the verification gate.

# Constraints

- Never skip or weaken existing assertions to make tests pass.
- Do not expand scope beyond the approved plan without updating the contract.
- Keep diffs small, readable, and consistent with project conventions.
