# Ptechstack — Rust Backend & Systems Pack

[![Validate Pack](https://github.com/TranNhatPhi/ptechstack-rust-pack/actions/workflows/validate.yml/badge.svg)](https://github.com/TranNhatPhi/ptechstack-rust-pack/actions/workflows/validate.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Official Rust backend & CLI skill pack for **[Ptechstack](https://github.com/TranNhatPhi/ptechstack)** — works across **Claude Code**, **Gemini CLI**, **Codex**, and **ChatGPT Web**.

## Install

```bash
ptechstack init
ptechstack install github:TranNhatPhi/ptechstack --subdir registry
ptechstack install github:TranNhatPhi/ptechstack-rust-pack
ptechstack sync --compact
ptechstack budget
```

## Included Contents

- **Skills**: `rust-idiomatic-impl` (`RW`), `rust-safety-and-perf-review` (`RO`)
- **Workflow**: `rust-backend-delivery` (typed errors, zero-unwrap, independent safety/async review, cargo test + clippy gates)
- **Policy**: `rust-systems-safety` (protects `.cargo/credentials*` & `.env*`, blocks unapproved `cargo publish` & force pushes)
