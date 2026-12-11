# Contributing to Ptechstack

Welcome! Ptechstack is an open, provider-agnostic engineering workflow platform. Anyone can contribute core improvements **or** publish their own standalone community skill/workflow library on GitHub.

## Ways to Contribute

1. **Publish your own Community Library Pack** (recommended for domain/stack/provider extensions like `ptechstack-claude-*`, `ptechstack-rust`, `ptechstack-security`, `ptechstack-nextjs`):
   - Generate a starter repo:
     ```bash
     ptechstack new-pack my-ptechstack-pack
     ```
   - Or fork [`examples/community-pack-template/`](examples/community-pack-template/).
   - Push to GitHub and open a PR adding your pack to **[`marketplace/index.json`](marketplace/index.json)** (auto-validated by CI!) and [`COMMUNITY_PACKS.md`](COMMUNITY_PACKS.md).
2. **Add a Declarative Custom AI Adapter** (zero Rust fork required!):
   - Create a YAML manifest under `.ptechstack/adapters/<tool>.yaml` (see [`examples/custom-adapters/cline.yaml`](examples/custom-adapters/cline.yaml) and [`aider.yaml`](examples/custom-adapters/aider.yaml)).
   - Run `ptechstack adapters` and `ptechstack sync --compact` to test, then share it in a community pack or open a PR.
3. **Add or improve Core Skills & Workflows** under `registry/`.
4. **Harden Core Engine & Policy Enforcement** (`crates/ptechstack-core`, `crates/ptechstack-workflow`, `crates/ptechstack-policy`) — read [`GOVERNANCE.md`](GOVERNANCE.md) for the RFC process and [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).

## Pull Request Checklist

- [ ] Every new/edited skill follows the Universal Skill Format (`SKILL.md` YAML frontmatter + clear Objective, Process, Constraints).
- [ ] Read-only skills (`codebase-investigation`, `architect`, `code-review`, etc.) set `read_only: true`.
- [ ] Every workflow declares at least one `completion.require` gate.
- [ ] `cargo test --workspace` and `node tests/conformance/validate-registry.mjs` pass cleanly.
- [ ] No API keys, credentials, or secrets committed anywhere.

## License & Attribution

Contributions are licensed under the MIT License. If adapting ideas or workflows from upstream open-source projects (such as the original MIT-licensed Pstack ecosystem), preserve proper license notices and attribution.
