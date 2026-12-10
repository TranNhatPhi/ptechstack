# Conformance & Parity Tests

This suite verifies that every registry and community library pack conforms to the **Universal Pstack** specification before syncing to AI adapters.

## Run locally (Node.js 20+, zero dependencies)

```bash
node tests/conformance/validate-registry.mjs
```

## Run full Rust engine & adapter parity tests (Rust 1.80+)

```bash
cargo test --workspace
cargo run -p pstack-cli -- validate --registry ./registry
cargo run -p pstack-cli -- validate --registry ./examples/community-pack-template
cargo run -p pstack-cli -- validate --registry ./examples/pstack-claude-pack
```
