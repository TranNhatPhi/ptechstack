# Ptechstack v1.6 — Launch Wave 2 Playbook

Ready-to-publish, authentic developer posts for **Ptechstack v1.6.0** — now live across **6 distribution channels**:
- **NPM / `npx`**: https://www.npmjs.com/package/ptechstack (`npx -y ptechstack@1.6.0`)
- **Homebrew Tap**: https://github.com/TranNhatPhi/homebrew-tap (`brew tap TranNhatPhi/tap && brew install ptechstack`)
- **VS Code Marketplace**: https://marketplace.visualstudio.com/items?itemName=trannhatphi.ptechstack-vscode
- **Open VSX (Cursor / Windsurf / VSCodium)**: https://open-vsx.org/extension/trannhatphi/ptechstack-vscode
- **GitHub Actions Marketplace**: `TranNhatPhi/ptechstack@v1.6.0`
- **Rust / crates.io**: `cargo install ptechstack-cli` (via `.github/workflows/publish-crates.yml`)
- **Live Ecosystem Hub**: https://trannhatphi.github.io/ptechstack/

> Every number below is reproducible locally via `node scripts/run-benchmark.mjs` on `ptechstack 1.6.0` (no unverified marketing claims).

---

## 1. Hacker News — `Show HN`

- **Submit URL**: `https://github.com/TranNhatPhi/ptechstack`
- **Best Posting Time**: Tuesday–Thursday, **20:00 – 22:30 ICT** (8:00–10:30 AM US Eastern)
- **Title** *(78 chars — factual HN style, zero hype)*:
```text
Show HN: Ptechstack – Pure-Rust Progressive Disclosure compiler for 7+ AI CLIs
```

- **First Comment (post immediately after submitting)**:
```text
Hi HN! I built Ptechstack after seeing our CLAUDE.md / .cursorrules files grow past 2,500–6,000 tokens—meaning every single chat turn paid for deployment checklists, security rubrics, and language guides even when fixing a 3-line bug.

Ptechstack v1.6 (MIT, pure Rust with zero OpenSSL/C deps) solves two problems from one source of truth:

1. Progressive Disclosure compilation: Author skills, workflows, and policies once in Markdown/YAML, and compile lean ~324–352 token trigger indexes across 7 built-in platforms (Claude Code, Gemini CLI, OpenAI Codex, ChatGPT Web, Cursor .mdc with alwaysApply: false, GitHub Copilot instructions, Windsurf model_decision) plus declarative YAML custom adapters (Cline, Aider, Zed, Amazon Q) without forking the core.

2. Security & trust boundaries in Rust (not just prompt instructions):
- PolicyEngine enforces read-only reviewer roles (blocking arbitrary RunCommand while permitting allowlisted checks), tokenized shell-free command parsing, and fs::canonicalize workspace path containment against symlink escape.
- Open Community Marketplace (`ptechstack marketplace --remote`) with Ed25519 asymmetric publisher signing (`keygen` / `sign` / `verify-pack`), pre-install static security & SemVer compatibility auditing (`ptechstack audit-pack`), and recursive dependency resolution.
- Dual-transport pure-Rust MCP server (`ptechstack mcp` stdio or `--http --port 8787`, 8 tools) and token-bounded cross-AI handoff packets anchored to `pinned_commit_sha`.

You can measure your own repo without modifying any files:

    npx -y ptechstack import ./CLAUDE.md --dry-run

(Also installable via `brew tap TranNhatPhi/tap && brew install ptechstack`, VS Code Marketplace, Open VSX for Cursor/Windsurf, or GitHub Actions.)

Reproducible benchmark suite (`node scripts/run-benchmark.mjs` on v1.6.0):
- Monolithic rule import savings: 53.1% (Next.js starter) to 71.2% (polyglot monorepo) to 93.5% (real README.md)
- Core 5-skill registry sync: ~2,445 -> ~335 always-on tokens/turn (86.3% reduction) across 8/8 synced adapters in ~400–470 ms

Live Token Calculator + Marketplace + Custom Adapter YAML Builder:
https://trannhatphi.github.io/ptechstack/

Curious how other multi-tool teams here keep Claude Code, Cursor, Codex, and Copilot rules aligned without bloating every prompt turn or relying purely on prompt-level guardrails.
```

---

## 2. Dev.to / Hashnode — Technical Deep-Dive Article (v1.6)

- **Title**:
```text
I Hardened a Pure-Rust Multi-AI Workflow Engine: 53–93% Less Always-On Token Bloat, Ed25519 Pack Signing & 6 Distribution Channels
```
- **Tags**: `rust`, `ai`, `opensource`, `mcp`
- **Body**:
```markdown
When engineering teams run **Claude Code** in the terminal, **Cursor** or **Windsurf** in the IDE, and **GitHub Copilot** or **Gemini CLI** for reviews, three problems show up fast:

1. **Always-on token bloat**: Monolithic `CLAUDE.md` / `.cursorrules` / `AGENTS.md` files quietly grow to 2,000–7,000+ tokens and get billed on *every single turn*.
2. **Rule drift across tools**: Updating one policy means manually editing 4–7 incompatible config files.
3. **Prompt-only security**: Telling an agent "you are read-only, don't touch `.env`" in Markdown is a polite suggestion, not an enforcement boundary.

I just shipped **Ptechstack v1.6.0** (MIT, pure Rust) to tackle all three — and it is now live across **npm (`npx`)**, **Homebrew**, **VS Code Marketplace**, **Open VSX (Cursor/Windsurf)**, **GitHub Actions Marketplace**, and **crates.io**.

### 1. Preview Your Token Savings in 5 Seconds (Zero File Changes)

```bash
npx -y ptechstack import ./CLAUDE.md --dry-run
```

On four reproducible benchmark fixtures (`node scripts/run-benchmark.mjs` running `ptechstack 1.6.0`):

| Fixture | Lazy Skills Extracted | Before (Always-On) | After (Compact Index) | Savings |
| --- | :---: | :---: | :---: | :---: |
| Small Startup (Next.js App Router) | 4 | ~699 tok | ~328 tok | **53.1%** |
| Medium Backend (Rust Axum + Postgres) | 5 | ~1,008 tok | ~392 tok | **61.1%** |
| Large Enterprise Polyglot Monorepo | 8 | ~1,578 tok | ~455 tok | **71.2%** |
| Real Repo Document (Ptechstack README.md) | 15 | ~7,787 tok | ~510 tok | **93.5%** |

Drop `--dry-run` and Ptechstack backs up your original rule file to `.ptechstack/backups/`, extracts lazy-loaded `SKILL.md` modules, and compiles **Progressive Disclosure** indexes across **7 built-in AI platforms + custom YAML adapters** (`Cline`, `Aider`, `Zed`, `Amazon Q`):

- **Claude Code** (`CLAUDE.md` + `.claude/skills/`)
- **Gemini CLI** (`GEMINI.md` + `.gemini/skills/`)
- **OpenAI Codex** (`AGENTS.md` + `.agents/skills/`)
- **Cursor** (`.cursor/rules/ptechstack-core.mdc` + `alwaysApply: false` lazy skills)
- **GitHub Copilot** (`.github/copilot-instructions.md` + `.github/instructions/*.instructions.md`)
- **Windsurf** (`.windsurf/rules/ptechstack-core.md` + `trigger: model_decision`)
- **ChatGPT Web** + **Pure-Rust Dual-Transport MCP** (`ptechstack mcp --http --port 8787`, 8 tools)

### 2. What Changed in v1.5 → v1.6: Real Security & Marketplace Trust

After a deep source-level security audit, I closed 12 P0/P1 architectural gaps and built the **Public Marketplace Trust Engine**:

- **Hardened `PolicyEngine`**: Read-only reviewer roles now strictly block `RunCommand` (only allowlisted read-only checks pass), command strings are parsed with a shell-free tokenizer blocking wrappers/metacharacters (`bash -c`, `|`, `&&`, `$(...)`), and workspace paths are verified with `fs::canonicalize` to prevent symlink escapes.
- **Ed25519 Asymmetric Publisher Signing**: Publishers generate keypairs (`ptechstack keygen`), sign community packs (`ptechstack sign --private-key`), and users verify integrity with public keys (`ptechstack verify-pack --public-key`) — zero shared secrets.
- **Pre-Install Security Auditor (`ptechstack audit-pack`)**: Scans every pack before installation for symlink escapes, leaked secrets/tokens, dangerous shell commands, deprecation flags, and SemVer `ptechstack_compat` compatibility:

```bash
npx -y ptechstack@1.6.0 audit-pack --pack ./examples/ptechstack-claude-pack
npx -y ptechstack@1.6.0 marketplace --remote
```

- **Fail-Closed Team API & Rustls Remote Worker**: Dedicated `PTECHSTACK_WORKER_TOKEN`, mandatory JWT `exp`/`iss`/`aud`, strict PostgreSQL error propagation (`503` instead of silent fallback in Team mode), HTTPS-only remote worker via `reqwest` (`rustls-tls`), and atomic lease/fencing tokens with Dead-Letter Queue.

### 3. Install Anywhere in One Line

- **Zero-install CLI**: `npx -y ptechstack doctor --fix`
- **Homebrew (macOS/Linux)**: `brew tap TranNhatPhi/tap && brew install ptechstack`
- **VS Code**: Search `Ptechstack` on [VS Code Marketplace](https://marketplace.visualstudio.com/items?itemName=trannhatphi.ptechstack-vscode)
- **Cursor / Windsurf**: Search `Ptechstack` on [Open VSX](https://open-vsx.org/extension/trannhatphi/ptechstack-vscode)
- **GitHub Actions**: `uses: TranNhatPhi/ptechstack@v1.6.0`
- **Rust / Cargo**: `cargo install ptechstack-cli`

### Explore & Contribute

- **GitHub (MIT)**: https://github.com/TranNhatPhi/ptechstack
- **Live Ecosystem Hub (Calculator + Marketplace + Adapter Builder)**: https://trannhatphi.github.io/ptechstack/
- **Reproducible Benchmarks**: `docs/BENCHMARKS.md`

PRs for new community packs (`marketplace/index.json`) and custom YAML adapters are welcome and auto-validated by CI!
```

---

## 3. Reddit — `r/rust` / `r/ClaudeAI` / `r/cursor` (Technical Lessons-Learned Framing)

> **Tip for Reddit**: Avoid salesy titles. Lead with the technical architecture or concrete problem solved so moderators & readers engage constructively.

- **Title (for `r/ClaudeAI` or `r/cursor`)**:
```text
I built an open-source Rust CLI to split bloated CLAUDE.md / .cursorrules into lazy-loaded Progressive Disclosure skills across 7+ AI tools (benchmarks + VS Code/Cursor extension)
```
- **Title (for `r/rust`)**:
```text
Ptechstack v1.6: A pure-Rust (zero OpenSSL) CLI, MCP server, and Ed25519-signed skill marketplace for AI coding tools
```
- **Body**:
```markdown
If you bounce between Claude Code, Cursor, Windsurf, Copilot, or Gemini CLI, you've probably noticed two annoyances:
1. Monolithic `CLAUDE.md` / `.cursorrules` files silently burn 1,500–6,000+ always-on tokens on *every* turn.
2. Keeping rules and policies synced across different IDEs and CLIs turns into copy-paste drift.

I built **Ptechstack** (MIT, pure Rust — `ed25519-dalek`, `reqwest` with `rustls-tls`, zero C/OpenSSL deps) to compile one Markdown/YAML source of truth into native Progressive Disclosure configs (`alwaysApply: false` for Cursor, `model_decision` for Windsurf, lean `<400`-token indexes for Claude/Gemini/Codex/Copilot) plus declarative YAML custom adapters (Cline, Aider, Zed).

**What's new in v1.6.0:**
- **Zero-write dry-run preview**: `npx -y ptechstack import ./CLAUDE.md --dry-run` (reproducible benchmark suite shows 53.1%–93.5% always-on token reduction depending on rule size)
- **Pre-install pack security auditor**: `ptechstack audit-pack` (checks symlink escape, secret leaks, shell injection patterns, SemVer compatibility, and Ed25519 signatures)
- **Live remote marketplace**: `ptechstack marketplace --remote` + recursive dependency resolver
- **Dual-transport pure-Rust MCP server**: `ptechstack mcp --http --port 8787` (8 tools, including `pinned_commit_sha` cross-AI handoff packets)
- **Install anywhere**: `npx ptechstack`, `brew tap TranNhatPhi/tap && brew install ptechstack`, VS Code Marketplace, Open VSX (Cursor/Windsurf), and GitHub Actions.

Repo (MIT): https://github.com/TranNhatPhi/ptechstack
Live Calculator & Custom Adapter Builder: https://trannhatphi.github.io/ptechstack/

Happy to answer any technical questions about the Rust policy engine, Ed25519 pack signing, or the token benchmark methodology!
```

---

## 4. Viblo / Cộng đồng Dev Việt Nam

- **Tiêu đề**:
```text
Ptechstack v1.6: Bộ công cụ Rust mã nguồn mở giảm 53–93% token AI, đồng bộ 7+ IDE/CLI, ký Ed25519 & cài 1 chạm qua npx / Homebrew / VS Code
```
- **Tags**: `AI`, `Rust`, `MCP`, `OpenSource`, `VSCode`, `Cursor`
- **Nội dung**:
```markdown
Chào anh em dev,

Mình vừa hoàn thiện bản **Ptechstack v1.6.0** (mã nguồn mở MIT, lõi 100% thuần Rust) giúp xử lý 3 nỗi đau lớn khi dùng song song nhiều công cụ AI code như **Claude Code**, **Cursor**, **Windsurf**, **GitHub Copilot**, **Gemini CLI**, **Codex**:

1. **Đốt token ngầm ở mọi lượt chat**: File `CLAUDE.md` / `.cursorrules` càng lớn thì mọi lượt hỏi đáp đều phải trả tiền nạp lại toàn bộ quy tắc không liên quan.
2. **Lệch rule giữa các công cụ**: Sửa 1 checklist bảo mật phải đi sửa tay ở 4–7 nơi khác nhau.
3. **Thiếu ranh giới bảo mật thực sự**: Chỉ nhắc AI bằng prompt rất dễ bị vượt rào khi chạy lệnh hoặc đọc file nhạy cảm.

### Kết quả đo thực tế (tự chạy lại được bằng `node scripts/run-benchmark.mjs` trên v1.6.0)
- Tách file rule nguyên khối sang **Progressive Disclosure** (`ptechstack import --dry-run`): giảm **53.1% – 93.5%** lượng token nạp cố định mỗi lượt chat.
- Đồng bộ 1 lệnh `ptechstack sync --compact`: tạo cùng lúc cấu hình chuẩn cho **8/8 nền tảng** (7 nền tảng tích hợp sẵn + Custom Adapter YAML như Cline/Aider/Zed), giảm từ **~2,445 xuống ~335 tokens/lượt (-86.3%)**, đạt **Grade A (100/100)**.

### Điểm nổi bật mới ở v1.6.0
- **Public Marketplace Trust Engine**:
  - `ptechstack audit-pack`: quét bảo mật tĩnh trước khi cài pack (symlink escape, lộ secret/API key, lệnh shell nguy hiểm, kiểm tra tương thích SemVer).
  - `ptechstack marketplace --remote`: tải danh sách Community Pack trực tiếp qua HTTPS (`rustls`) và tự cài đệ quy dependencies.
  - Ký & xác thực pack bằng chữ ký bất đối xứng **Ed25519** (`keygen` / `sign` / `verify-pack`).
- **PolicyEngine & Worker chuẩn production**: khóa chặt role read-only không được chạy lệnh tùy ý, kiểm tra đường dẫn `canonicalize` chống vượt thư mục gốc, xác thực API fail-closed và Worker dùng HTTPS (`rustls`) + lease/fencing token.

### Cài đặt trên mọi nền tảng (đều đã mở công khai!)
- **Không cần cài (chạy ngay)**: `npx -y ptechstack import ./CLAUDE.md --dry-run`
- **Homebrew (macOS / Linux)**: `brew tap TranNhatPhi/tap && brew install ptechstack`
- **VS Code Marketplace**: tìm `Ptechstack` (hoặc [link trực tiếp](https://marketplace.visualstudio.com/items?itemName=trannhatphi.ptechstack-vscode))
- **Cursor / Windsurf (Open VSX)**: tìm `Ptechstack` (hoặc [link trực tiếp](https://open-vsx.org/extension/trannhatphi/ptechstack-vscode))
- **GitHub Actions CI Gate**: `uses: TranNhatPhi/ptechstack@v1.6.0`
- **Live Ecosystem Hub (Tính token tiết kiệm + Marketplace + Trình tạo Custom Adapter YAML)**: https://trannhatphi.github.io/ptechstack/
- **GitHub (MIT)**: https://github.com/TranNhatPhi/ptechstack

Rất mong nhận thêm góp ý kỹ thuật hoặc PR đóng góp Community Pack từ anh em dev Việt Nam!
```

---

## 5. LinkedIn & X / Twitter

### LinkedIn Post
```text
Most teams using Claude Code, Cursor, Copilot, and Windsurf silently burn 50–90% of input tokens loading giant always-on rule files on every single turn—and rely on prompt text instead of real policy boundaries.

Just shipped Ptechstack v1.6.0 (MIT, pure Rust), now live across 6 distribution channels:

✅ Progressive Disclosure compiler: 53.1%–93.5% always-on token reduction (reproducible via `node scripts/run-benchmark.mjs`)
✅ Native sync across 7 AI platforms + YAML Custom Adapters (Cline, Aider, Zed, Amazon Q)
✅ Public Marketplace Trust Engine: `audit-pack` security & SemVer scanner + Ed25519 asymmetric publisher signing + `--remote` HTTPS registry
✅ Hardened Rust PolicyEngine (read-only command guards, canonical path containment) & pure-Rust dual-transport MCP server (8 tools)

Install anywhere:
• CLI (zero-install): npx -y ptechstack import ./CLAUDE.md --dry-run
• Homebrew: brew tap TranNhatPhi/tap && brew install ptechstack
• VS Code Marketplace: https://marketplace.visualstudio.com/items?itemName=trannhatphi.ptechstack-vscode
• Cursor / Windsurf (Open VSX): https://open-vsx.org/extension/trannhatphi/ptechstack-vscode
• GitHub Action: TranNhatPhi/ptechstack@v1.6.0
• Live Ecosystem Hub: https://trannhatphi.github.io/ptechstack/
• GitHub: https://github.com/TranNhatPhi/ptechstack

Would love feedback from engineering leads running multi-agent workflows!
#OpenSource #RustLang #AIAgents #MCP #ClaudeCode #Cursor #DevTools
```

### X / Twitter (1-Tweet Launch Hook)
```text
Shipped Ptechstack v1.6 (MIT, pure Rust):

• Cut 53–93% of CLAUDE.md / .cursorrules always-on token bloat
• Sync 7 AI platforms + YAML custom adapters (Cline, Aider, Zed)
• `audit-pack` security scanner + Ed25519 pack signing + pure-Rust HTTP MCP (8 tools)
• Live on npm, Homebrew, VS Code Marketplace, Open VSX (Cursor/Windsurf) & GitHub Actions

Zero-write preview:
npx -y ptechstack import ./CLAUDE.md --dry-run

Repo: https://github.com/TranNhatPhi/ptechstack
Hub: https://trannhatphi.github.io/ptechstack/
```

---

## 6. Awesome Lists PR Snippets

- **`awesome-mcp-servers` (Development Tools / Aggregators)**:
```markdown
- [Ptechstack](https://github.com/TranNhatPhi/ptechstack) - Pure-Rust dual-transport (stdio + HTTP) MCP server (8 tools) and Progressive Disclosure compiler that syncs Agent Skills, policies, and `pinned_commit_sha` cross-AI handoff packets across 7+ AI coding platforms.
```
- **`awesome-claude-code` / `awesome-cursorrules`**:
```markdown
- [Ptechstack](https://github.com/TranNhatPhi/ptechstack) - Pure-Rust CLI, VS Code/Cursor extension, and GitHub Action that splits monolithic `CLAUDE.md`/`.cursorrules` into lazy-loaded Progressive Disclosure skills (-53% to -93% always-on tokens) with Ed25519-signed community packs.
```
