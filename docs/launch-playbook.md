# GitHub Growth & Launch Playbook — Ptechstack

A practical checklist to maximize developer discovery, community pack adoption, and GitHub stars for **Ptechstack**.

---

## 1. Repository Polish Checklist (5 Minutes on GitHub UI)

- [ ] **Social Preview Image**: Go to `Settings → General → Social preview → Edit` and upload `docs/images/banner.jpg` so every shared link on X, Reddit, LinkedIn, and Discord renders a crisp preview card.
- [ ] **Repository Description**:
  > `Stop burning AI tokens on bloated rules. One-source-of-truth Rust CLI & workflow platform for Claude Code, Gemini CLI, Codex & ChatGPT Web.`
- [ ] **GitHub Topics** (add all):
  `claude-code`, `gemini-cli`, `codex`, `chatgpt`, `agent-skills`, `mcp`, `token-optimization`, `ai-agents`, `multi-agent`, `rust`, `developer-tools`, `llm-workflow`
- [ ] **Enable GitHub Discussions** (`Settings → Features → Discussions`) with categories: `Show & Tell (Community Packs)`, `Ideas`, `Q&A`.
- [x] **Publish Real Binaries**: Tag `v0.3.0` published with Windows/macOS/Linux binaries + `checksums.txt`.
- [x] **Publish 2 Companion Repos**:
  - `TranNhatPhi/ptechstack-claude-pack` (real installable pack)
  - `TranNhatPhi/ptechstack-pack-template` (Template repository enabled)
- [ ] **Ready-to-post Launch Drafts**: See [`docs/launch-posts.md`](launch-posts.md) for copy-paste posts for Show HN, Reddit, X, Viblo/VN, and Awesome Lists.

---

## 2. Record a 20-Second Terminal Demo GIF (Highest Star-Conversion Asset)

Use [Charmbracelet VHS](https://github.com/charmbracelet/vhs) or ScreenToGif to capture:
```bash
ptechstack init
ptechstack install github:TranNhatPhi/ptechstack --subdir registry
ptechstack sync --compact
ptechstack budget
```
Place the GIF right under the Hero Banner in `README.md` so visitors immediately see real token savings in 10 seconds.

---

## 3. Launch Posts (Copy-Paste & Adapt)

### Show HN / Reddit (`r/ClaudeAI`, `r/ChatGPTCoding`, `r/GeminiAI`, `r/vibecoding`, `r/rust`)

**Title ideas:**
- *Show HN: Ptechstack – Cut always-on AI token bloat and sync Agent Skills across Claude Code, Gemini CLI, Codex, and ChatGPT*
- *I got tired of bloated CLAUDE.md files burning tokens and syncing 4 AI coding tools — so I built a Rust compiler for lazy-loaded Agent Skills*

**Key technical points to lead with (developers love real engineering, not hype):**
1. **The problem**: Monolithic `CLAUDE.md` / prompt packs load thousands of tokens of unused checklists on *every single turn*, lock you to one AI tool, and rely on "prompt-only safety".
2. **How Ptechstack fixes it**:
   - **Progressive Disclosure (`ptechstack sync --compact`)**: Root rule files become a lean trigger index (<800 tokens); full skills load lazily on demand.
   - **`ptechstack budget`**: Quantifies always-on token footprint vs. monolithic baseline right in your terminal.
   - **Adaptive tiers (`--tier quick | standard | strict`)**: No 6-step ceremony for a 5-line fix.
   - **Hard Rust guardrails**: Policy Engine blocks read-only reviewers from writing files; Workflow Engine blocks `TESTING -> COMPLETED` without recorded evidence; Coordinator enforces independent cross-provider review + Git worktree isolation.
   - **Open ecosystem**: Anyone can publish a GitHub library pack (`ptechstack new-pack`) and share it via `ptechstack install github:<owner>/<pack>`.

---

## 4. Long-Term Passive Star Channels (Awesome Lists)

Open clean, concise PRs adding Ptechstack to relevant curated GitHub lists:
- `awesome-claude-code`
- `awesome-mcp-servers`
- `awesome-ai-coding` / `awesome-ai-agents`
- `awesome-agent-skills`
- `awesome-rust` (Developer Tools / CLI section)

## 5. Community Pack Network Effect

Publish 2–3 high-demand starter packs (`ptechstack-claude-pack`, `ptechstack-rust-pack`, `ptechstack-nextjs-pack`) and invite contributors to list their own packs in `COMMUNITY_PACKS.md` — every pack author naturally brings their team and followers back to Ptechstack.
