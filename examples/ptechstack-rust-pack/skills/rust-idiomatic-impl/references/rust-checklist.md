# Rust Implementation & Verification Checklist

- [ ] No `.unwrap()` / `.expect()` in non-test production code paths
- [ ] Typed errors propagated with `?` and clear context
- [ ] No blocking I/O or `std::sync::Mutex` held across `.await` points
- [ ] Any `unsafe` block has a verified `// SAFETY:` invariant comment
- [ ] `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` pass with exit code 0
