# Ptechstack v1.4 — Launch Wave 2 Playbook (Show HN, Dev.to, Viblo, LinkedIn, X)

Ready-to-publish, authentic developer posts for **Ptechstack v1.4.1** (NPM live, GitHub Actions Marketplace live, 7+ AI Platforms, Live Ecosystem Hub, Open Marketplace, Cross-AI Handoff Packets).

---

## 1. Hacker News — `Show HN`

- **Submit URL**: `https://github.com/TranNhatPhi/ptechstack`
- **Best Posting Time**: Tuesday–Thursday, **20:00 – 22:30 ICT** (8:00–10:30 AM US Eastern)
- **Title** *(<= 80 chars, authentic HN style — no hype/emojis)*:
```text
Show HN: Ptechstack – Pure-Rust Progressive Disclosure compiler for 7+ AI CLIs
```

- **First Comment (post immediately after submitting)**:
```text
Hi HN! I built Ptechstack after noticing our team's CLAUDE.md / .cursorrules files had quietly grown past 3,300+ tokens—meaning every single chat turn paid for deployment checklists, security rubrics, and language playbooks even when fixing a 3-line bug.

Ptechstack is a pure-Rust, MIT-licensed CLI (also installable via `npx ptechstack`) built around two ideas:

1. Progressive Disclosure compilation: Write skills, workflows, and safety policies once in Markdown/YAML, and compile lean ~377-token trigger indexes to 7 native platforms (Claude Code, Gemini CLI, Codex, ChatGPT Web, Cursor .mdc with `alwaysApply: false`, GitHub Copilot instructions, and Windsurf `model_decision`) plus declarative YAML custom adapters (Cline, Aider, Zed, Amazon Q, etc.) with zero core fork.

2. Typed cross-AI coordination instead of replaying transcripts: A built-in dual-transport Rust MCP server (`ptechstack mcp` stdio or `--http --port 8787`, 8 tools) and `ptechstack handoff` generate token-bounded task packets anchored to `pinned_commit_sha`, diff stats, and test evidence.

If you want to measure your own repo without changing any files:

    npx -y ptechstack import ./CLAUDE.md --dry-run

(Also works on README.md, GEMINI.md, AGENTS.md, or .cursorrules — on our own README it splits 6,356 always-on tokens down to ~510 tokens/turn, a 92% reduction.)

Live token calculator + searchable community marketplace + custom adapter YAML builder:
https://trannhatphi.github.io/ptechstack/

Curious how other multi-tool teams here handle keeping Claude Code, Cursor, Codex, and Copilot rules in sync without bloating every turn!
```

---

## 2. Dev.to — Launch Wave 2 Article (v1.4)

- **Title**:
```text
Cut 88–92% of CLAUDE.md & .cursorrules Token Bloat in One Command (7+ AI Platforms, Pure Rust + npx)
```
- **Tags**: `ai`, `rust`, `opensource`, `mcp`
- **Body**:
```markdown
If your team uses more than one AI coding tool — say **Claude Code** in the terminal, **Cursor** or **Windsurf** in the IDE, and **GitHub Copilot** or **Gemini CLI** for reviews — you've probably hit two annoying problems:

1. **Always-on token bloat**: Your `CLAUDE.md` / `.cursorrules` / `AGENTS.md` keeps growing into a 3,000–6,000 token wiki that gets billed on *every single chat turn*.
2. **Rule drift & tool lock-in**: Updating one security checklist means copy-pasting across 4–7 incompatible config formats.

I just shipped **Ptechstack v1.4** (MIT, pure Rust, zero-install via `npx`) to solve both from one source of truth.

### 1. Measure Your Own Repo in 5 Seconds (Zero Writes)

Run `--dry-run` on any existing monolithic rule file:

```bash
npx -y ptechstack import ./CLAUDE.md --dry-run
```

On Ptechstack's own `README.md`, here is the live output:

```text
Before (monolithic always-on):  ~ 6,356 tokens/turn
After  (compact root index):    ~   510 tokens/turn
Estimated per-turn savings:       92.0%
```

Drop `--dry-run` and Ptechstack backs up your original file to `.ptechstack/backups/`, extracts lazy-loaded `SKILL.md` modules, and compiles native **Progressive Disclosure** outputs across **7 built-in AI platforms**:

- **Claude Code** (`CLAUDE.md` + `.claude/skills/`)
- **Gemini CLI** (`GEMINI.md` + `.gemini/skills/`)
- **OpenAI Codex** (`AGENTS.md` + `.agents/skills/`)
- **Cursor** (`.cursor/rules/ptechstack-core.mdc` + `alwaysApply: false` lazy skills)
- **GitHub Copilot** (`.github/copilot-instructions.md` + `.github/instructions/*.instructions.md`)
- **Windsurf** (`.windsurf/rules/ptechstack-core.md` + `trigger: model_decision`)
- **ChatGPT Web** + **Pure-Rust Dual-Transport MCP** (`ptechstack mcp --http --port 8787`, 8 tools)

### 2. Add Any External AI Tool via YAML (No Rust Fork Required)

Using **Cline, Roo Code, Aider, Zed, Amazon Q, or Continue.dev**? Drop a declarative manifest into `.ptechstack/adapters/<tool>.yaml` (or generate one interactively on our [Live Ecosystem Hub](https://trannhatphi.github.io/ptechstack/#adapter-builder)) and `ptechstack sync --compact` picks it up automatically.

### 3. Typed Cross-AI Handoff Packets (`pinned_commit_sha`)

Switching a task from Claude Code to Gemini CLI for independent read-only review shouldn't mean dumping 50k tokens of chat history:

```bash
npx -y ptechstack handoff --task TASK-42 --from claude-code --to gemini-cli
```

It outputs a typed, token-bounded packet (`pinned_commit_sha`, branch, `git diff --stat`, test status, and `next_action`) — also exposed via the 8th MCP tool `ptechstack.get_handoff_packet`.

### 4. Enforce Token Budgets on Every PR (GitHub Marketplace Action)

Add 6 lines to `.github/workflows/ci.yml`:

```yaml
- uses: TranNhatPhi/ptechstack@v1.4.1
  with:
    max-always-on: 800
    min-score: 80
    comment-pr: true
```

### Try It & Contribute a Community Pack

- **GitHub**: https://github.com/TranNhatPhi/ptechstack
- **Live Ecosystem Hub (Calculator + Marketplace + Adapter Builder)**: https://trannhatphi.github.io/ptechstack/
- **NPM**: https://www.npmjs.com/package/ptechstack

Anyone can submit their own skill or adapter pack via PR to `marketplace/index.json` (CI validates schema automatically). Would love feedback from anyone running multi-agent workflows in production!
```

---

## 3. Viblo — Bài Tiếng Việt (SEO-Friendly, Dễ Hiểu)

- **Tiêu đề** *(~62 ký tự, rõ ràng & dễ hiểu)*:
```text
Giảm 88% token AI cho Claude, Cursor, Copilot bằng 1 lệnh npx
```
- **Tags**: `AI`, `Rust`, `MCP`, `OpenSource`, `DeveloperTools`
- **Nội dung**:
```markdown
Khi dev team dùng song song **Claude Code**, **Cursor**, **GitHub Copilot**, **Windsurf**, hay **Gemini CLI**, gần như ai cũng gặp 2 vấn đề:

1. **Tốn token ngầm ở mọi lượt chat**: File `CLAUDE.md` / `.cursorrules` phình lên vài nghìn token và bị nạp lại ở *mọi turn*, kể cả khi chỉ sửa 3 dòng code.
2. **Mỗi AI một kiểu config**: Sửa 1 quy tắc review/security phải đi copy-paste lại cho 4–7 công cụ khác nhau.

Mình vừa ra mắt **Ptechstack v1.4** (mã nguồn mở MIT, lõi viết bằng Rust, chạy ngay qua `npx` không cần cài Rust) để giải quyết triệt để vấn đề này theo kiến trúc **One Core + Progressive Disclosure**.

### 1. Kiểm tra ngay repo của bạn đang "đốt" bao nhiêu token (không sửa file)

```bash
npx -y ptechstack import ./CLAUDE.md --dry-run
```

Ptechstack sẽ tách các mục dài trong `CLAUDE.md` / `.cursorrules` thành các `SKILL.md` nạp lười (chỉ nạp khi đúng bước) và giữ file gốc dưới ~400 token. Trên chính `README.md` của dự án, lượng token always-on giảm từ **~6,356 xuống ~510 tokens/lượt (tiết kiệm 92%)**.

### 2. Đồng bộ 1 lần ra 7+ nền tảng AI (và tự mở rộng bằng YAML)

Chạy `npx -y ptechstack sync --compact` sẽ biên dịch đồng bộ sang:
- **Claude Code**, **Gemini CLI**, **OpenAI Codex**, **ChatGPT Web**
- **Cursor** (`.cursor/rules/*.mdc` với `alwaysApply: false`)
- **GitHub Copilot** (`.github/copilot-instructions.md`)
- **Windsurf** (`.windsurf/rules/*.md` với `trigger: model_decision`)
- **Custom Adapter (Cline, Aider, Zed, Amazon Q...)**: chỉ cần đặt 1 file YAML ở `.ptechstack/adapters/<tool>.yaml`, không cần sửa code lõi!

### 3. Bàn giao task giữa nhiều AI không cần gửi lại lịch sử chat (`ptechstack handoff`)

```bash
npx -y ptechstack handoff --task TASK-01 --from claude-code --to gemini-cli
```

Tạo gói handoff gọn có gắn sẵn `pinned_commit_sha`, `git diff --stat`, kết quả test và `next_action` — AI thứ hai có thể kéo trực tiếp qua MCP tool `ptechstack.get_handoff_packet` (`ptechstack mcp --http --port 8787`).

### 4. Gắn cổng kiểm tra Token Budget lên GitHub Pull Request trong 6 dòng

Action đã có trên **GitHub Marketplace**:

```yaml
- uses: TranNhatPhi/ptechstack@v1.4.1
  with:
    max-always-on: 800
    min-score: 80
    comment-pr: true
```

### Trải nghiệm & Đóng góp cộng đồng
- **Live Ecosystem Hub (Tính tiền tiết kiệm + Open Marketplace + Tạo Custom Adapter YAML)**: https://trannhatphi.github.io/ptechstack/
- **GitHub (MIT)**: https://github.com/TranNhatPhi/ptechstack
- **NPM**: https://www.npmjs.com/package/ptechstack

Rất mong nhận góp ý từ anh em dev Việt Nam! Nếu anh em có bộ skill/rule hay cho Go, Java Spring, Flutter hay DevOps, có thể mở PR vào `marketplace/index.json` để đưa lên Open Marketplace nhé.
```

---

## 4. LinkedIn & X / Twitter

### LinkedIn Post (tiếng Anh hoặc song ngữ)
```text
Most AI coding setups silently burn 80–90% of input tokens by loading giant CLAUDE.md / .cursorrules files on every single turn—and lock your team into one AI vendor.

Just shipped Ptechstack v1.4 (MIT, pure Rust, zero-install via npx):
✅ Cut ~88.6% always-on tokens via Progressive Disclosure (`npx ptechstack import ./CLAUDE.md --dry-run`)
✅ Native sync to 7 AI platforms: Claude Code, Gemini CLI, Codex, Cursor, Copilot, Windsurf, ChatGPT Web
✅ Pluggable YAML Custom Adapters (Cline, Aider, Zed, Amazon Q) — zero core fork
✅ Typed Cross-AI Handoff Packets with `pinned_commit_sha` + Pure-Rust HTTP MCP Server (8 tools)
✅ Official GitHub Marketplace Action (`TranNhatPhi/ptechstack@v1.4.1`) for PR Token Budget & Eval Gates
✅ Open Community Marketplace (`marketplace/index.json`)

Live Token Calculator & Ecosystem Hub: https://trannhatphi.github.io/ptechstack/
GitHub: https://github.com/TranNhatPhi/ptechstack

Would love feedback from teams running multi-AI workflows!
#OpenSource #RustLang #AIAgents #MCP #ClaudeCode #Cursor #DevTools
```

### X / Twitter (1-Tweet Hook)
```text
Shipped Ptechstack v1.4 (MIT, pure Rust + npx):

- Cut ~88.6% of CLAUDE.md / .cursorrules always-on token bloat in 1 command
- Native sync to 7 AI platforms + YAML Custom Adapters (Cline, Aider, Zed...)
- Pure-Rust HTTP MCP (8 tools) + `pinned_commit_sha` handoff packets
- Live on GitHub Actions Marketplace

Try zero-write preview:
npx -y ptechstack import ./CLAUDE.md --dry-run

Hub: https://trannhatphi.github.io/ptechstack/
Repo: https://github.com/TranNhatPhi/ptechstack
```
