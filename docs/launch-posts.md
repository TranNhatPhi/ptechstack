# Ptechstack v0.8.0 — Ready-to-Publish Launch & Star Growth Kit

All metrics below are measured directly on the compiled `ptechstack.exe` binary (`registry` + `ptechstack-claude-pack`: 7 skills, 6 workflows, 2 policies, 16 lazy-loaded skill assets across Claude Code, Gemini CLI, OpenAI Codex, and ChatGPT Web):
- **Monolithic always-on baseline**: `~3,316 tokens/turn`
- **Ptechstack Progressive Disclosure (`--compact`)**: `~377 tokens/turn` (**88.6% per-turn input token savings**)
- **Interactive Calculator & Live Demo**: https://trannhatphi.github.io/ptechstack
- **GitHub Core Repo**: https://github.com/TranNhatPhi/ptechstack

---

## 1. Dev.to & Hashnode — Deep-Dive Technical Article (v0.8.0)

**Title:**
```text
I Built a Pure-Rust Multi-AI Control Plane That Cuts CLAUDE.md Token Burn by 88.6% (CLI + MCP + Axum API + PostgreSQL + OIDC)
```

**Tags (Dev.to max 4):** `rust`, `ai`, `opensource`, `devtools`

**Body (copy-paste directly):**
```markdown
![Ptechstack — Multi-AI Engineering Workflow Platform](https://raw.githubusercontent.com/TranNhatPhi/ptechstack/main/docs/images/banner.jpg)

If you switch between **Claude Code**, **Gemini CLI**, **OpenAI Codex**, and **ChatGPT Web** across the same repository, you've probably felt two painful bottlenecks:

1. **Always-on Token Bloat**: Stuffing coding standards, security checklists, and review rules into `CLAUDE.md` / `GEMINI.md` / `AGENTS.md` forces you to pay input tokens for *every rule* on *every turn*—even for a 3-line bugfix.
2. **Prompt-Only "Safety" & Fragmented Governance**: Telling an AI *"don't edit files while reviewing"* or *"run tests before finishing"* inside a prompt is not an enforceable contract—and scaling that across a team requires RBAC, audit trails, and real telemetry.

Over the past few releases, I built and open-sourced **[Ptechstack](https://github.com/TranNhatPhi/ptechstack)** (MIT License, pure Rust, zero C/OpenSSL dependencies) to solve both—and **v0.8.0** just shipped!

👉 **Try the interactive Token & USD Savings Calculator:** [https://trannhatphi.github.io/ptechstack](https://trannhatphi.github.io/ptechstack)

---

### 1. Progressive Disclosure: Measured 88.6% Always-on Token Reduction

Instead of dumping all skills into root rule files, `ptechstack sync --compact` compiles a tiny **<400-token trigger index** into `CLAUDE.md`, `GEMINI.md`, `AGENTS.md`, and `.ptechstack/chatgpt/`, while keeping full `SKILL.md` and `references/` assets **lazy-loaded on demand**.

Real `ptechstack budget` output on 7 skills / 16 assets:

```text
Ptechstack — Token Budget Report
======================================
Always-on threshold: 800 tokens/turn

Always-on rule files (loaded every turn):
  - CLAUDE.md      ~  377 tokens (1510 bytes)
  - GEMINI.md      ~  377 tokens (1510 bytes)
  - AGENTS.md      ~  377 tokens (1510 bytes)

Lazy-loaded skill assets: 16 file(s), ~2939 total tokens (loaded ONLY on demand)
Monolithic baseline (if all skills were always-on): ~3316 tokens/turn
Ptechstack always-on average:                       ~377 tokens/turn
Estimated per-turn input token savings:             88.6%
```

![Token Optimization Flow](https://raw.githubusercontent.com/TranNhatPhi/ptechstack/main/docs/images/token-optimization.svg)

---

### 2. What's New in v0.4 → v0.8.0

Ptechstack evolved from a single-user CLI into a complete **Local-First → Team Control Plane**:

- **1-Command Workspace Doctor (`ptechstack doctor --fix`)**: Audits workspace config, registry validity, all 4 AI adapters, token overhead, and runs a 4-dimension **Evaluation Benchmark (`0–100 / Grade A–F`)**—then auto-fixes safe defaults toward **Grade A (100/100)**.
- **Built-in Dual-Transport MCP Server**:
  - Native Rust stdio (`claude mcp add ptechstack -- ptechstack mcp`)
  - Zero-dependency HTTP MCP for ChatGPT Web with Bearer auth (7 tools)
- **Zero-Dependency 6-Screen Local Web Dashboard (`npm run dashboard`)**: Overview, Task Monitor with 1-click approval, Skill Registry, Workflow Explorer, Token Budget Analytics, and Evaluations & OTel Traces.
- **Pure-Rust Axum 0.8 Team REST API (`ptechstack-api`)**:
  - Packaged right alongside `ptechstack` in every Windows/macOS/Linux release binary!
  - Live **PostgreSQL 16 persistence** (`tokio-postgres` + `migrations/001_initial_schema.sql`) with seamless local fallback.
  - **Bearer Token + OIDC JWT (HS256) + GitHub OAuth SSO** with org/group-to-RBAC mapping (`Owner`, `Admin`, `Developer`, `Reviewer`, `Viewer`).
  - **OpenTelemetry OTLP/JSON Exporter** (`ptechstack telemetry` & `GET /api/telemetry/otlp`) compatible with Jaeger, Grafana Tempo, and OTel Collector.
- **Self-Host the Whole Stack in 1 Command**: `docker compose up -d` (PostgreSQL 16 + Axum API + HTTP MCP + Web Dashboard).

---

### 3. Try It in 15 Seconds (No Rust Needed)

**Windows (PowerShell):**
```powershell
irm https://raw.githubusercontent.com/TranNhatPhi/ptechstack/main/scripts/install.ps1 | iex
ptechstack doctor --fix
ptechstack budget
```

**macOS / Linux:**
```bash
curl -fsSL https://raw.githubusercontent.com/TranNhatPhi/ptechstack/main/scripts/install.sh | bash
ptechstack doctor --fix
ptechstack budget
```

---

### 4. Community Skill Pack Ecosystem

Anyone can publish a GitHub skill library for their stack or team:
- [`TranNhatPhi/ptechstack-claude-pack`](https://github.com/TranNhatPhi/ptechstack-claude-pack)
- [`TranNhatPhi/ptechstack-nextjs-pack`](https://github.com/TranNhatPhi/ptechstack-nextjs-pack)
- [`TranNhatPhi/ptechstack-python-ai-pack`](https://github.com/TranNhatPhi/ptechstack-python-ai-pack)
- [`TranNhatPhi/ptechstack-rust-pack`](https://github.com/TranNhatPhi/ptechstack-rust-pack)
- [`TranNhatPhi/ptechstack-pack-template`](https://github.com/TranNhatPhi/ptechstack-pack-template) *(GitHub Template Repo)*

**Repo:** [https://github.com/TranNhatPhi/ptechstack](https://github.com/TranNhatPhi/ptechstack)
**Calculator:** [https://trannhatphi.github.io/ptechstack](https://trannhatphi.github.io/ptechstack)

If Ptechstack cuts your token bill or simplifies your multi-AI setup, a ⭐ on GitHub helps others discover it. What adapter, pack, or OTel integration would you want in v0.9?
```

---

## 2. Viblo / Group AI Dev Việt Nam / Facebook — Bài Cập Nhật v0.8.0 (Tiếng Việt)

**Tiêu đề:**
```text
Ptechstack v0.8.0 (Open-Source Rust): Giảm 88.6% token AI + Axum Team API, PostgreSQL, OIDC/GitHub SSO, OTLP Trace và 1 lệnh `doctor --fix` đạt Grade A
```

**Tags (Viblo — gõ rồi nhấn Enter từng tag):** `AI`, `Rust`, `Open Source`, `MCP`, `DevOps`

**Nội dung:**
```markdown
![Ptechstack — Multi-AI Engineering Workflow Platform](https://raw.githubusercontent.com/TranNhatPhi/ptechstack/main/docs/images/banner.jpg)

Sau bài giới thiệu trước, mình vừa nâng cấp **[Ptechstack](https://github.com/TranNhatPhi/ptechstack)** (MIT, viết thuần Rust, không phụ thuộc C/OpenSSL) lên **v0.8.0** — biến từ một CLI cá nhân thành một **Multi-AI Engineering Control Plane** hoàn chỉnh cho cả dev cá nhân lẫn team dùng song song **Claude Code, Gemini CLI, OpenAI Codex và ChatGPT Web**.

👉 **Thử ngay máy tính đo số tiền & token tiết kiệm cho team bạn:** [https://trannhatphi.github.io/ptechstack](https://trannhatphi.github.io/ptechstack)

---

### Có gì nổi bật trong v0.8.0?

1. **Giảm 88.6% Always-on Token nhờ Progressive Disclosure (`ptechstack sync --compact`)**:
   - Thay vì nhồi hàng nghìn dòng rules vào `CLAUDE.md` / `GEMINI.md` / `AGENTS.md`, Ptechstack chỉ sinh chỉ mục **~377 tokens/turn** (so với **~3,316 tokens/turn** theo kiểu monolithic) và nạp lười (`lazy-load`) từng `SKILL.md` đúng lúc cần.
2. **Mới: `ptechstack doctor --fix` — Tự chẩn đoán & kéo dự án lên Grade A (100/100)**:
   - Tự kiểm tra cấu hình, registry, độ đồng bộ 4 AI, token budget, Git CLI và chấm điểm 4 chiều (`Evaluation Benchmark`). Thêm `--fix` sẽ tự sửa và đồng bộ gọn cả 4 AI chỉ trong 1 lệnh.
3. **Mới: `ptechstack-api` (Rust Axum 0.8) đóng gói sẵn trong bản cài 1 dòng**:
   - Cài 1 dòng nhận luôn cả 2 file thực thi `ptechstack` và `ptechstack-api` (không cần cài Rust).
   - Kết nối trực tiếp **PostgreSQL 16** (`DATABASE_URL` + `migrations/001_initial_schema.sql`), tự fallback về local file khi chạy cá nhân.
   - Hỗ trợ **Bearer Token + OIDC JWT (HS256) + GitHub OAuth SSO** kèm tự động ánh xạ group → **5 vai trò RBAC** (`Owner`, `Admin`, `Developer`, `Reviewer`, `Viewer`).
4. **OpenTelemetry OTLP/JSON (`ptechstack telemetry`) & Web Dashboard 6 màn hình**:
   - Xuất trực tiếp trace chuẩn `resourceSpans` đẩy sang Jaeger / Grafana Tempo / OTel Collector.
   - Chạy trọn bộ self-hosted (`PostgreSQL 16 + Axum API + HTTP MCP + Web Dashboard`) bằng đúng 1 lệnh: `docker compose up -d`.

---

### Cài và trải nghiệm trong 15 giây

**Windows (PowerShell):**
```powershell
irm https://raw.githubusercontent.com/TranNhatPhi/ptechstack/main/scripts/install.ps1 | iex
ptechstack doctor --fix
ptechstack budget
ptechstack telemetry --limit 10
```

**macOS / Linux:**
```bash
curl -fsSL https://raw.githubusercontent.com/TranNhatPhi/ptechstack/main/scripts/install.sh | bash
ptechstack doctor --fix
ptechstack budget
```

### Hệ sinh thái Pack cộng đồng miễn phí
- Core CLI + API + Dashboard: https://github.com/TranNhatPhi/ptechstack
- Calculator & Landing Page: https://trannhatphi.github.io/ptechstack
- 4 Official Packs: `ptechstack-claude-pack`, `ptechstack-nextjs-pack`, `ptechstack-python-ai-pack`, `ptechstack-rust-pack`
- Tự tạo thư viện riêng: https://github.com/TranNhatPhi/ptechstack-pack-template

Anh em thử `ptechstack doctor` trên repo đang làm xem điểm token & grade ra sao nhé! Nếu thấy hữu ích cho mình xin 1 ⭐ trên GitHub để tiếp tục làm v0.9 (VS Code / JetBrains extension + Cloud Worker)!
```

---

## 3. X (Twitter) & LinkedIn — v0.8.0 Launch Thread

**Post 1 (Hook + attach `docs/images/banner.jpg`):**
> Stop burning 88% of your AI input tokens on bloated `CLAUDE.md` / `GEMINI.md` / `AGENTS.md` files.
>
> Just shipped **Ptechstack v0.8.0** (MIT, pure Rust) — a multi-AI workflow CLI, MCP server & Axum Team API for Claude Code, Gemini CLI, Codex & ChatGPT Web.
>
> Try the live Token Savings Calculator: https://trannhatphi.github.io/ptechstack 🧵👇

**Post 2 (Measured proof + attach `docs/images/token-optimization.svg`):**
> Real `ptechstack budget` output (7 skills, 16 lazy-loaded assets synced to 4 AIs):
> • Monolithic always-on rules: ~3,316 tokens/turn
> • Ptechstack Progressive Disclosure: ~377 tokens/turn (**88.6% saved**)
>
> Run `ptechstack doctor --fix` on any repo to optimize & hit Grade A (100/100) in 1 command.

**Post 3 (Enterprise/Team stack in v0.8):**
> v0.8.0 scales from solo dev to team control plane:
> • Dual binaries (`ptechstack` + `ptechstack-api`) in 1-line install
> • PostgreSQL 16 + OIDC JWT / GitHub OAuth SSO + 5-role RBAC
> • OpenTelemetry OTLP/JSON export (`ptechstack telemetry`)
> • Built-in MCP server + 6-screen local Web Dashboard
> • `docker compose up -d`

**Post 4 (CTA + Community Packs):**
> 5 ready-to-install packs (Claude, Next.js, Python AI, Rust + GitHub Template) — zero vendor lock-in.
>
> Repo (MIT): https://github.com/TranNhatPhi/ptechstack
> Calculator: https://trannhatphi.github.io/ptechstack
>
> If this trims your token bill, drop a ⭐ on GitHub!

---

## 4. LinkedIn Single Post (High Engagement for Tech Leads / Staff Engineers)

```text
We talk a lot about model pricing, but one of the quietest token leaks in AI coding is bloated always-on instruction files (`CLAUDE.md`, `GEMINI.md`, `AGENTS.md`).

On a team using Claude Code, Gemini CLI, Codex, and ChatGPT Web together, monolithic prompt packs easily inject 3,000+ tokens on EVERY single turn—plus create drift and rely on prompt-only "please don't edit files during review" rules.

I just open-sourced Ptechstack v0.8.0 (MIT, pure Rust) to fix this from local CLI up to team governance:

✅ Progressive Disclosure (`ptechstack sync --compact`) — measured 88.6% reduction in always-on input tokens (~3,316 → ~377 tokens/turn)
✅ `ptechstack doctor --fix` — 1-command workspace audit & auto-fix to Grade A (100/100)
✅ Built-in Dual-Transport MCP Server (native Rust stdio + HTTP for ChatGPT Web)
✅ Pure-Rust Axum Team API (`ptechstack-api`) with PostgreSQL 16, OIDC/GitHub SSO role mapping, 5-Role RBAC & OpenTelemetry OTLP/JSON traces
✅ Zero-dependency 6-screen Local Web Dashboard + `docker compose up -d`

Test how much your team can save with the live calculator:
👉 https://trannhatphi.github.io/ptechstack

GitHub (MIT, 1-line install for Windows/macOS/Linux):
👉 https://github.com/TranNhatPhi/ptechstack

#OpenSource #RustLang #AIAgents #ClaudeCode #MCP #DevTools #LLM
```

---

## 5. GitHub Discussions — Welcome & Show-and-Tell Post (Pin in Repo!)

**Title:** `Welcome to Ptechstack v0.8! Share your Token Savings, Eval Grade & Custom Packs 🚀`
**Category:** `Show and tell`

```markdown
Welcome to **Ptechstack**! 👋

If you just installed `ptechstack` + `ptechstack-api` (v0.8.0), try running:

```bash
ptechstack doctor --fix
ptechstack budget
```

Drop a reply below with:
1. Your `ptechstack budget` savings % (before vs after Progressive Disclosure)
2. Which AI tools you combine (Claude Code, Gemini CLI, Codex, ChatGPT Web)
3. Any custom **Community Pack** you built using [`TranNhatPhi/ptechstack-pack-template`](https://github.com/TranNhatPhi/ptechstack-pack-template) so we can feature it in `COMMUNITY_PACKS.md`!

Live Token Savings Calculator: https://trannhatphi.github.io/ptechstack
```

---

## 6. Awesome-List PR Tracker & New High-ROI Targets

### Already Submitted (Track & Follow Up)
| Repository | PR | Status / Next Action |
| :--- | :--- | :--- |
| `rust-unofficial/awesome-rust` | #3188 | Submitted — monitor maintainer review |
| `e2b-dev/awesome-ai-sdks` | #483 | CLA signed + all CI checks green — waiting for merge |
| `punkpeye/awesome-mcp-servers` | #22454 | Submitted to Glama (`Dockerfile` + `glama.json`) — once Glama approves, update line 1551 with live Glama score badge |

### 3 High-Star Awesome Lists to Submit Next (Zero Cost, Fast GitHub Web PR)
1. **`hesreallyhim/awesome-claude-code`** (Direct Claude Code audience!)
   - **Entry**:
     ```markdown
     - [Ptechstack](https://github.com/TranNhatPhi/ptechstack) - Pure-Rust CLI, MCP server, and Progressive Disclosure compiler that cuts always-on `CLAUDE.md` token bloat by ~88% while syncing Agent Skills, workflows, and hard safety policies across Claude Code, Gemini CLI, Codex, and ChatGPT Web.
     ```
2. **`e2b-dev/awesome-ai-agents`** (Same org as `awesome-ai-sdks`, CLA already signed!)
   - **Entry**:
     ```markdown
     - [Ptechstack](https://github.com/TranNhatPhi/ptechstack) — Provider-agnostic Rust multi-AI engineering workflow platform with Progressive Disclosure token optimization (~88.6% saved), built-in MCP server, Axum Team API (PostgreSQL + OIDC RBAC), and OpenTelemetry OTLP export.
     ```
3. **`appcypher/awesome-mcp-servers`** (Active MCP directory without Glama wait gate)
   - **Entry**:
     ```markdown
     - [Ptechstack](https://github.com/TranNhatPhi/ptechstack) — Built-in dual-transport (Rust stdio + HTTP) MCP server & multi-AI workflow compiler exposing 7 tools for token-budgeted context, skill discovery, verifiable tasks, and independent code review.
     ```

---

## 7. Show HN & Reddit (Post Once Accounts Pass New-Account Age Gate)

> Note: Keep using your Reddit & HN accounts naturally for ~7–14 days (helpful technical comments, no spam) before posting Show HN / `r/ClaudeAI` / `r/rust`.

- **Show HN Title**:
  `Show HN: Ptechstack v0.8 – Pure-Rust multi-AI workflow CLI, MCP server & Axum API cutting CLAUDE.md token burn by 88%`
- **Show HN URL**: `https://github.com/TranNhatPhi/ptechstack`
- **`r/rust` Title**:
  `Ptechstack v0.8: Pure-Rust workspace (7 crates + CLI + Axum Team API) with zero C/OpenSSL deps for token-optimized multi-AI workflows, PostgreSQL, OIDC SSO & OTLP traces`
- **`r/ClaudeAI` Title**:
  `I built a pure-Rust CLI + MCP server (Ptechstack) that cuts always-on CLAUDE.md token bloat by 88.6% and syncs skills across Claude Code, Gemini CLI, Codex & ChatGPT`
