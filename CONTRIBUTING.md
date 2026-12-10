# Contributing to Ptechstack

Welcome! Ptechstack is an open, provider-agnostic engineering workflow platform. Anyone can contribute core improvements **or** publish their own standalone community skill/workflow library on GitHub.

## Ways to Contribute

1. **Publish your own Community Library Pack** (recommended for domain/stack/provider extensions like `ptechstack-claude-*`, `ptechstack-rust`, `ptechstack-security`, `ptechstack-nextjs`):
   - Generate a starter repo:
     ```bash
     ptechstack new-pack my-ptechstack-pack
     ```
   - Or fork [`examples/community-pack-template/`](examples/community-pack-template/).
   - Push to GitHub and open a PR adding your repo to [`COMMUNITY_PACKS.md`](COMMUNITY_PACKS.md)!
2. **Add or improve Core Skills & Workflows** under `registry/`.
3. **Improve Adapters** (`crates/ptechstack-adapters`) for Claude Code, Gemini CLI, Codex, ChatGPT Web, or propose a new adapter.
4. **Harden Core Engine & Policy Enforcement** (`crates/ptechstack-core`, `crates/ptechstack-workflow`, `crates/ptechstack-policy`).

## Pull Request Checklist

- [ ] Every new/edited skill follows the Universal Skill Format (`SKILL.md` YAML frontmatter + clear Objective, Process, Constraints).
- [ ] Read-only skills (`codebase-investigation`, `architect`, `code-review`, etc.) set `read_only: true`.
- [ ] Every workflow declares at least one `completion.require` gate.
- [ ] `cargo test --workspace` and `node tests/conformance/validate-registry.mjs` pass cleanly.
- [ ] No API keys, credentials, or secrets committed anywhere.

## License & Attribution

Contributions are licensed under the MIT License. If adapting ideas or workflows from upstream open-source projects (such as the original MIT-licensed Pstack ecosystem), preserve proper license notices and attribution.
