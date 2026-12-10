# Ptechstack — Ready-to-Publish Launch Posts & Star Growth Kit

All numbers below come directly from running the compiled `ptechstack.exe v0.3.0` binary on the built-in `registry` + `ptechstack-claude-pack` (7 skills, 6 workflows, 2 policies, 16 skill assets synced to Claude Code, Gemini CLI, Codex, and ChatGPT Web).

---

## 1. Show HN (Hacker News)

**Title:**
```text
Show HN: Ptechstack – Rust CLI to cut always-on AI token bloat and sync skills across Claude Code, Gemini CLI, Codex, and ChatGPT
```

**URL:**
```text
https://github.com/TranNhatPhi/ptechstack
```

**First comment (post right after submitting):**
```text
Hi HN, I built Ptechstack after getting frustrated with two recurring problems while using Claude Code, Gemini CLI, Codex, and ChatGPT on the same codebases:

1. Always-on token bloat: Monolithic CLAUDE.md / prompt packs dump every checklist, review guide, and workflow into every single turn, burning input tokens and diluting attention even for a 5-line bugfix.
2. Prompt-only guardrails & tool fragmentation: Keeping instructions consistent across 4 tools meant copy-pasting rules, and "please don't edit files during review" in a prompt isn't an enforceable boundary.

How Ptechstack approaches this (pure Rust workspace, single static binary):

- One Source of Truth → Native Sync (`ptechstack sync --compact`): Write Agent Skills (`SKILL.md`), workflows (`*.yaml`), and policies (`*.yaml`) once. Ptechstack compiles lean Progressive Disclosure indexes (<400 tokens) to `CLAUDE.md`, `GEMINI.md`, `AGENTS.md`, and `.ptechstack/chatgpt/`, while full skills stay lazy-loaded on demand.
- Measured token budget (`ptechstack budget`): With 7 skills and 16 skill assets installed, always-on root files average ~377 tokens/turn vs ~3,236 tokens/turn monolithic (~88.3% per-turn savings).
- Bounded context packs (`ptechstack context-pack --max-tokens 3500`) & adaptive tiers (`--tier quick | standard | strict`) to avoid over-ceremony on small fixes.
- Verifiable execution & hard guardrails: Rust Policy Engine enforces read-only reviewers & protected paths; Workflow state machine forbids jumping `TESTING -> COMPLETED` without recorded evidence; Coordinator enforces independent cross-provider review + Git worktree isolation (`ptechstack task assign ... --isolate`).
- Community pack ecosystem: Anyone can publish a GitHub skill library (`ptechstack new-pack` or template repo `TranNhatPhi/ptechstack-pack-template`) and install it via `ptechstack install github:<owner>/<repo>` (validated before registration).

Repo: https://github.com/TranNhatPhi/ptechstack
Companion Claude pack: https://github.com/TranNhatPhi/ptechstack-claude-pack

Would love feedback on the Progressive Disclosure format and what adapters/packs would be most useful next!
```

---

## 2. Reddit — `r/ClaudeAI`, `r/ChatGPTCoding`, `r/vibecoding`, `r/GeminiAI`

**Title:**
```text
I got tired of bloated CLAUDE.md files burning tokens & manually syncing Claude Code, Gemini CLI, Codex, and ChatGPT — so I built Ptechstack (open-source Rust CLI)
```

**Body:**
```markdown
If you use more than one AI coding tool (e.g. Claude Code for implementation, Gemini CLI for big-repo exploration/review, Codex, or ChatGPT Web for architecture), you've probably hit two annoyances:

1. **Always-on token burn**: Packing all your skills, review checklists, and rules into `CLAUDE.md` means paying input tokens for *everything* on *every turn*.
2. **Sync fatigue & over-ceremony**: Copy-pasting rules across `.claude/`, `.gemini/`, `.agents/`, and ChatGPT Projects — plus forcing 6 heavy planning steps on a 5-line fix.

I built **Ptechstack** (MIT, single binary, no Rust needed to install) to fix both:

- **Progressive Disclosure (`ptechstack sync --compact`)**: Compiles a tiny `<400`-token trigger index into `CLAUDE.md`, `GEMINI.md`, `AGENTS.md`, and `.ptechstack/chatgpt/` while keeping full `SKILL.md` files lazy-loaded only when triggered.
- **Built-in token audit (`ptechstack budget`)**: On 7 skills / 16 assets synced to all 4 tools:
  - Monolithic always-on baseline: **~3,236 tokens/turn**
  - Ptechstack compact index: **~377 tokens/turn** (**88.3% per-turn input token savings**)
- **Adaptive ceremony (`--tier quick | standard | strict`)** + strictly bounded **`ptechstack context-pack --max-tokens 3500`**.
- **Real guardrails in Rust**: Blocks `TESTING -> COMPLETED` without recorded verification evidence, enforces read-only review roles, blocks independent reviewer from using the same provider as the developer, and isolates agents in dedicated Git worktrees (`--isolate`).
- **Shareable GitHub Packs**: Install community packs in 1 command (`ptechstack install github:TranNhatPhi/ptechstack-claude-pack`) or create your own from the GitHub template (`TranNhatPhi/ptechstack-pack-template`).

GitHub: https://github.com/TranNhatPhi/ptechstack

1-line install (Windows / macOS / Linux) is in the README. Curious how everyone here structures their `CLAUDE.md` / multi-AI workflows — feedback and PRs welcome!
```

---

## 3. Reddit — `r/rust`

**Title:**
```text
Ptechstack: A pure-Rust workspace (5 crates + CLI) for token-optimized multi-AI engineering workflows, policy enforcement, and Git worktree isolation
```

**Body:**
```markdown
Sharing a pure-Rust project I just released (`v0.3.0`, MIT): **Ptechstack** — a CLI and workflow engine that compiles one source of truth (Agent Skills, workflows, and safety policies) into native configs for Claude Code, Gemini CLI, Codex, and ChatGPT Web.

Highlights for Rust folks:
- **Zero C/OpenSSL dependencies**: Cross-compiles cleanly in GitHub Actions to Linux `x86_64`, macOS `arm64`/`x86_64`, and Windows MSVC with SHA-256 checksums.
- **5 focused crates**:
  - `ptechstack-core`: domain types, `WorkflowTier`, token estimator
  - `ptechstack-policy`: deterministic read-only/path/command guardrails (instruction vs policy separation)
  - `ptechstack-registry`: multi-layer registry merger, `SKILL.md` frontmatter parser & strict validator
  - `ptechstack-workflow`: task lifecycle state machine (forbids skipping evidence gates), `Coordinator` (enforces independent cross-provider review), `WorktreeManager`, `BudgetAnalyzer`, and bounded `ContextPacker`
  - `ptechstack-adapters`: native compilers with Progressive Disclosure (`--compact`) cutting always-on root rules from ~3,236 to ~377 tokens/turn (~88.3%)

Repo: https://github.com/TranNhatPhi/ptechstack
Always open to idiomatic Rust / Clippy / architecture feedback!
```

---

## 4. X (Twitter) — 5-Post Launch Thread

**Post 1 (Hook + attach `docs/images/banner.jpg`):**
> Stop burning 70–88% of your AI input tokens on bloated `CLAUDE.md` / prompt packs & copy-pasting rules across Claude Code, Gemini CLI, Codex, and ChatGPT.
>
> I just open-sourced **Ptechstack** (MIT, single Rust binary) — write skills & policies ONCE, sync everywhere with Progressive Disclosure. 🧵👇
>
> https://github.com/TranNhatPhi/ptechstack

**Post 2 (Token proof + attach `docs/images/token-optimization.svg`):**
> Most prompt frameworks dump every checklist into always-on context.
>
> `ptechstack sync --compact` compiles a lean `<400`-token trigger index and lazy-loads full `SKILL.md` files on demand.
>
> Real `ptechstack budget` output (7 skills, 16 assets):
> • Monolithic: ~3,236 tokens/turn
> • Ptechstack: ~377 tokens/turn (**88.3% saved**)

**Post 3 (Architecture + attach `docs/images/architecture-flow.svg`):**
> One source of truth → native sync to all 4 AI environments in 1 command:
> • Claude Code (`CLAUDE.md`, `.claude/`)
> • Gemini CLI (`GEMINI.md`, `.gemini/`)
> • Codex (`AGENTS.md`, `.agents/`)
> • ChatGPT Web (Skill Pack + MCP manifest)
>
> Zero vendor lock-in.

**Post 4 (Hard guardrails + attach `docs/images/task-lifecycle.svg`):**
> Prompts alone can't enforce safety. Ptechstack enforces it in Rust:
> • Human approval gates
> • Isolated Git worktrees per agent (`--isolate`)
> • Independent reviewer enforced across providers (e.g. Claude codes → Gemini reviews read-only)
> • No jumping `TESTING → COMPLETED` without verified test evidence.

**Post 5 (Community Packs + CTA + attach `docs/images/community-pack-guide.svg`):**
> Best part: anyone can publish & share their own GitHub skill library (just like `ptechstack-claude-pack`):
>
> `ptechstack install github:TranNhatPhi/ptechstack-claude-pack`
> `ptechstack sync --compact`
>
> Try it in 10 seconds (Windows/macOS/Linux) & star the repo if this saves you tokens! ⭐
> https://github.com/TranNhatPhi/ptechstack

---

## 5. Bài Tiếng Việt (Viblo / Group AI Dev Việt Nam / Facebook / LinkedIn)

**Tiêu đề:**
```text
Mình vừa open-source Ptechstack (Rust CLI): Giảm ~88% token nạp lặp khi dùng chung Claude Code, Gemini CLI, Codex và ChatGPT
```

**Nội dung:**
```markdown
Anh em nào dùng song song Claude Code, Gemini CLI, Codex và ChatGPT chắc đều gặp 2 nỗi đau lớn nhất của mấy bộ prompt / rules hiện nay:

1. **Đốt token mỗi lượt chat**: Nhồi hết skills, checklist review, rules vào `CLAUDE.md` / `GEMINI.md` → mỗi câu hỏi ngắn cũng phải trả tiền nạp hàng nghìn token thừa và làm AI bị loãng chú ý.
2. **Quy trình cứng nhắc + phải copy-paste giữa các AI**: Sửa bug 5 dòng cũng bắt chạy 6 bước nặng nề; đổi sang AI khác lại phải giải thích lại ngữ cảnh từ đầu; lại hay bị cảnh agent tự viết code rồi tự khen "đã test xong" mà chưa chạy test thật.

Mình vừa xây dựng và open-source **Ptechstack** (MIT, viết bằng Rust, cài 1 dòng không cần cài Rust) để giải quyết triệt để:

- **Progressive Disclosure (`ptechstack sync --compact`)**: Chỉ sinh bảng chỉ mục siêu gọn (~377 tokens) ở `CLAUDE.md`, `GEMINI.md`, `AGENTS.md`, còn chi tiết `SKILL.md` chỉ nạp đúng lúc cần dùng. Đo thật bằng `ptechstack budget` trên 7 skills / 16 file: giảm từ **~3,236 tokens/turn → ~377 tokens/turn (tiết kiệm 88.3%)**.
- **Adaptive Tiers (`--tier quick | standard | strict`)** & **`ptechstack context-pack --max-tokens 3500`**: Task nhỏ chạy gọn `tdd -> verify`, đóng gói ngữ cảnh có trần token rõ ràng.
- **Ép kỷ luật bằng Rust (không chỉ dặn bằng prompt)**:
  - Reviewer mặc định `read-only` và bị chặn nếu trùng provider với developer (vd: Claude code → Gemini review độc lập).
  - Cô lập nhánh bằng Git Worktree (`--isolate`).
  - Không thể chuyển `TESTING -> COMPLETED` nếu chưa có file evidence test pass.
- **Hệ sinh thái thư viện cộng đồng trên GitHub**: Ai cũng có thể tự tạo pack cho team/stack của mình bằng `ptechstack new-pack` hoặc bấm *"Use this template"* rồi cài bằng 1 lệnh `ptechstack install github:<owner>/<repo>`.

Link GitHub (có sẵn binary Windows/macOS/Linux cài 1 dòng + 4 sơ đồ quy trình):
- Core: https://github.com/TranNhatPhi/ptechstack
- Pack mẫu Claude Code: https://github.com/TranNhatPhi/ptechstack-claude-pack
- Template tự tạo thư viện riêng: https://github.com/TranNhatPhi/ptechstack-pack-template

Rất mong nhận góp ý từ anh em — nếu thấy hữu ích cho mình xin 1 ⭐ trên GitHub để có động lực phát triển tiếp v0.4 (ChatGPT MCP Server + Web Dashboard)!
```

---

## 6. Awesome-List PR Snippets & Target Repositories

Open clean, concise PRs adding Ptechstack to curated GitHub lists (long-term passive star growth):

### Target Lists (search exact active repos on GitHub)
- `hesreallyhim/awesome-claude-code` (Skills / Workflows / Tooling section)
- `punkpeye/awesome-mcp-servers` or `appcypher/awesome-mcp-servers` (Developer Tools / Workflows)
- `e2b-dev/awesome-ai-agents` / `kyrolabs/awesome-agents` (Coding & Multi-Agent Engineering)
- `rust-unofficial/awesome-rust` (Applications → Development tools)

### Official Companion Packs to Mention in Posts & PRs
- `TranNhatPhi/ptechstack` — Core CLI & 5 foundational skills/workflows
- `TranNhatPhi/ptechstack-claude-pack` — Claude Code subagent review & security audit
- `TranNhatPhi/ptechstack-nextjs-pack` — Next.js App Router, TS & perf/a11y
- `TranNhatPhi/ptechstack-python-ai-pack` — Python AI/LLM pipelines, Pydantic & cost/eval review
- `TranNhatPhi/ptechstack-rust-pack` — Idiomatic Rust, async safety & Clippy gates
- `TranNhatPhi/ptechstack-pack-template` — GitHub Template Repository ("Use this template")

### Markdown Entry (Copy-Paste)
```markdown
- [Ptechstack](https://github.com/TranNhatPhi/ptechstack) — Provider-agnostic Rust CLI & Progressive Disclosure compiler that syncs Agent Skills, workflows, and hard safety policies across Claude Code, Gemini CLI, Codex, and ChatGPT Web while cutting always-on token bloat (~88% measured savings).
```

### PR Description Template
```markdown
## Add Ptechstack

- **Repo**: https://github.com/TranNhatPhi/ptechstack (MIT License, Rust)
- **What it does**: Compiles one source of truth (`SKILL.md`, workflows, safety policies) natively to Claude Code, Gemini CLI, Codex, and ChatGPT Web with Progressive Disclosure (`ptechstack sync --compact`), built-in token bloat auditing (`ptechstack budget`), isolated Git worktrees, and shareable community skill packs.
- **Why it fits**: Solves always-on `CLAUDE.md` token bloat and cross-tool workflow fragmentation with prebuilt Windows/macOS/Linux binaries and verified CI.
```
