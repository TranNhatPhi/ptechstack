# Ptechstack Reproducible Benchmarks

> **Measured with**: `ptechstack 1.6.0` · **Date**: `2026-12-14` · **Environment**: `win32 x64` (`Intel(R) Xeon(R) CPU E5-2699 v3 @ 2.30GHz`) · **Iterations**: median of 3 runs
>
> Reproduce these exact numbers on your own machine anytime:
> ```bash
> node scripts/run-benchmark.mjs --write-doc
> ```

---

## 1. Monolithic Rule Import Benchmark (`ptechstack import --dry-run`)

Compares always-on input tokens per chat turn **before** vs. **after** splitting monolithic `CLAUDE.md` / `AGENTS.md` rule files into Progressive Disclosure lazy-loaded `SKILL.md` modules across 4 real/realistic fixtures under [`benchmarks/fixtures/`](../benchmarks/fixtures/):

| Corpus / Fixture | Lazy Skills Extracted | Before (Always-On) | After (Compact Index) | Always-On Savings | Median Latency |
| --- | :---: | :---: | :---: | :---: | :---: |
| Small Startup (Next.js App Router) | 4 | ~699 | ~328 | **53.1%** | 103.3 ms |
| Medium Backend (Rust Axum + Postgres) | 5 | ~1,008 | ~392 | **61.1%** | 89.6 ms |
| Large Enterprise Polyglot Monorepo | 8 | ~1,578 | ~455 | **71.2%** | 89.5 ms |
| Real Repo Document (Ptechstack README.md) | 15 | ~7,905 | ~510 | **93.5%** | 87 ms |

---

## 2. Core Registry Sync, Latency & Evaluation Benchmark

Measured on a fresh workspace initialized with Ptechstack's built-in 5-skill core registry + 1 declarative custom adapter (`cline.yaml`):

| Operation | Median Latency (3 runs) | Measured Output |
| --- | :---: | --- |
| `ptechstack validate` | **101.9 ms** | All core skills, workflows & policies validated |
| `ptechstack sync --compact` | **410.3 ms** | Compiled all synced AI platforms + custom YAML adapter |
| `ptechstack budget --json` | **98.5 ms** | **~2,445 → ~335 tokens/turn (86.3% saved)** |
| `ptechstack eval --json` | **115.9 ms** | **Grade A (100/100)** |
| `ptechstack handoff --json` | **959.8 ms** | Typed packet **~103 tokens** (capped at 2,000, anchored to `pinned_commit_sha`) |

---

## 3. Multi-AI Adapter Compatibility & Footprint Matrix

Exact root index size written by a single `ptechstack sync --compact` call:

| AI Platform | Generated Root Index | Status | Size | Always-On Tokens |
| --- | --- | :---: | :---: | :---: |
| **Claude Code** | `CLAUDE.md` | Synced | 1298 B | ~324 tok |
| **Gemini CLI** | `GEMINI.md` | Synced | 1298 B | ~324 tok |
| **OpenAI Codex** | `AGENTS.md` | Synced | 1298 B | ~324 tok |
| **ChatGPT Web** | `.ptechstack/chatgpt/PROJECT_INSTRUCTIONS.md` | Synced | 1377 B | ~343 tok |
| **Cursor** | `.cursor/rules/ptechstack-core.mdc` | Synced | 1411 B | ~352 tok |
| **GitHub Copilot** | `.github/copilot-instructions.md` | Synced | 1346 B | ~336 tok |
| **Windsurf** | `.windsurf/rules/ptechstack-core.md` | Synced | 1404 B | ~350 tok |
| **Cline (Custom YAML)** | `.clinerules/00-ptechstack-core.md` | Synced | 1331 B | ~332 tok |

---

## 4. Estimated API Cost Impact (Transparent Assumptions)

Based on the core workspace savings (**2,110 tokens saved/turn**), for a **5-developer team** averaging **80 AI turns/dev/day** across **22 workdays/month** (18.6M input tokens/month avoided):

| Model Input Tier | Rate (per 1M input tokens) | Est. Annual Savings (Uncached Input) |
| --- | :---: | :---: |
| **Claude Sonnet** | $3.00 | **~$668 / year** |
| **OpenAI GPT-4o / Codex** | $2.50 | **~$557 / year** |
| **Gemini Pro** | $1.25 | **~$279 / year** |

---

## 5. Methodology & Honest Limitations

1. **Deterministic Token Estimator**: Token counts use Ptechstack's built-in heuristic (`max(ceil(bytes/4), ceil(words*4/3))`) rather than provider-specific BPE tokenizers (cl100k / o200k / SentencePiece), so exact provider billing may vary by ±5–10%.
2. **Prompt Caching**: Providers offering automatic prompt caching (e.g., Anthropic / OpenAI cached input discounts) reduce raw dollar cost on repeated prefixes, though Progressive Disclosure still reduces context window noise, cache-write cost, and instruction dilution.
3. **What Is NOT Benchmarked Here**: End-to-end LLM task accuracy across different foundation models depends on the chosen model and prompt; this benchmark specifically measures **deterministic CLI latency, always-on token footprint, adapter parity, and bounded handoff packet sizing**.
