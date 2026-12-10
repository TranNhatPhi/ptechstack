---
name: rust-idiomatic-impl
version: 0.1.0
description: Implement idiomatic Rust services and libraries with typed errors (thiserror/anyhow), zero unwrap in production paths, and full cargo test/clippy gates.
category: implementation
read_only: false
allowed_tools:
  - read_file
  - write_file
  - edit_file
  - run_tests
tags:
  - rust
  - backend
  - axum
  - systems
---

# Objective

Ship clean, panic-free, Clippy-clean Rust code with explicit ownership, typed errors, and comprehensive unit and integration tests.

# Process

1. Model domain errors cleanly with `thiserror` in libraries and `anyhow` in binaries; propagate errors via `?`.
2. Avoid `.unwrap()` and `.expect()` in production code paths; handle edge cases explicitly with `Result`/`Option`.
3. Keep async code non-blocking (never hold `std::sync::Mutex` across `.await` or run blocking I/O on Tokio worker threads).
4. Write unit tests covering both success and error paths, then verify `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings`.

# Constraints

- Never introduce `unsafe` blocks unless strictly required and accompanied by a `// SAFETY:` proof comment.
- Do not add heavy C/OpenSSL dependencies when pure-Rust alternatives fit cleanly.
