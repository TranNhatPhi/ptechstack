#!/usr/bin/env node
/**
 * Ptechstack Reproducible Benchmark Suite
 * Measures real token reduction, CLI execution latency (ms), 7+ adapter parity,
 * and cross-AI handoff packet sizing using the actual `ptechstack` Rust binary.
 *
 * Usage:
 *   node scripts/run-benchmark.mjs
 *   node scripts/run-benchmark.mjs --bin C:\path\to\ptechstack.exe --write-doc
 */
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { spawnSync } from "node:child_process";

const ROOT = path.resolve(
  path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1")),
  ".."
);

const args = process.argv.slice(2);
function getArg(flag, fallback = "") {
  const idx = args.indexOf(flag);
  return idx !== -1 && args[idx + 1] ? args[idx + 1] : fallback;
}
const writeDoc = args.includes("--write-doc");
const runsPerOp = Math.max(1, Number(getArg("--runs", "5")));

function parseSemverTuple(verStr) {
  const m = String(verStr || "").match(/(\d+)\.(\d+)\.(\d+)/);
  return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : [0, 0, 0];
}

function compareSemver(a, b) {
  for (let i = 0; i < 3; i++) {
    if (a[i] !== b[i]) return a[i] - b[i];
  }
  return 0;
}

function probeBinaryVersion(binPath) {
  const res = spawnSync(binPath, ["--version"], { encoding: "utf8" });
  if (res.status !== 0) return null;
  return (res.stdout || "").trim();
}

function discoverBinary() {
  const explicitRaw = getArg("--bin", process.env.PTECHSTACK_BIN || "");
  if (explicitRaw) {
    const explicit =
      explicitRaw.includes("/") || explicitRaw.includes("\\") || fs.existsSync(explicitRaw)
        ? path.resolve(explicitRaw)
        : explicitRaw;
    const ver = probeBinaryVersion(explicit);
    if (!ver) throw new Error(`Specified --bin failed to execute: ${explicit}`);
    return { bin: explicit, version: ver };
  }

  const exeName = process.platform === "win32" ? "ptechstack.exe" : "ptechstack";
  const candidates = [
    path.join(ROOT, "target", "release", exeName),
    path.join(ROOT, "target", "debug", exeName),
    "ptechstack",
  ];

  if (process.env.LOCALAPPDATA) {
    candidates.push(path.join(process.env.LOCALAPPDATA, "Ptechstack", "bin", exeName));
    const npxCache = path.join(process.env.LOCALAPPDATA, "npm-cache", "_npx");
    if (fs.existsSync(npxCache)) {
      for (const dir of fs.readdirSync(npxCache)) {
        const cand = path.join(npxCache, dir, "node_modules", "ptechstack", "vendor", exeName);
        if (fs.existsSync(cand)) candidates.push(cand);
      }
    }
  }
  if (process.env.HOME) {
    candidates.push(path.join(process.env.HOME, ".local", "bin", exeName));
  }

  let best = null;
  for (const cand of candidates) {
    if (cand !== "ptechstack" && !fs.existsSync(cand)) continue;
    const ver = probeBinaryVersion(cand);
    if (!ver) continue;
    const tuple = parseSemverTuple(ver);
    if (!best || compareSemver(tuple, best.tuple) > 0) {
      best = { bin: cand, version: ver, tuple };
    }
  }
  if (!best) {
    throw new Error(
      "Could not locate a `ptechstack` binary. Pass --bin <path> or install via `npm install -g ptechstack`."
    );
  }
  return { bin: best.bin, version: best.version };
}

function runCli(bin, cliArgs, cwd) {
  const t0 = performance.now();
  const res = spawnSync(bin, cliArgs, { cwd, encoding: "utf8" });
  const elapsedMs = performance.now() - t0;
  if (res.status !== 0) {
    const errMsg = res.error ? `\nerror: ${res.error.message}` : "";
    throw new Error(
      `Command failed: ${bin} ${cliArgs.join(" ")}${errMsg}\nstdout: ${res.stdout}\nstderr: ${res.stderr}`
    );
  }
  return { stdout: res.stdout, stderr: res.stderr, elapsedMs };
}

function median(nums) {
  const sorted = [...nums].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 === 0 ? (sorted[mid - 1] + sorted[mid]) / 2 : sorted[mid];
}

function estimateTokens(text) {
  const trimmed = (text || "").trim();
  if (!trimmed) return 0;
  return Math.max(Math.ceil(trimmed.length / 4), Math.ceil((trimmed.split(/\s+/).length * 4) / 3));
}

function measureOp(bin, cliArgs, cwd, iterations) {
  const times = [];
  let lastStdout = "";
  for (let i = 0; i < iterations; i++) {
    const r = runCli(bin, cliArgs, cwd);
    times.push(r.elapsedMs);
    lastStdout = r.stdout;
  }
  return {
    medianMs: Math.round(median(times) * 10) / 10,
    minMs: Math.round(Math.min(...times) * 10) / 10,
    maxMs: Math.round(Math.max(...times) * 10) / 10,
    stdout: lastStdout,
  };
}

const { bin, version } = discoverBinary();
const verTuple = parseSemverTuple(version);
const supportsImport = compareSemver(verTuple, [1, 1, 0]) >= 0;
const supportsHandoff = compareSemver(verTuple, [1, 3, 0]) >= 0;

const FIXTURES = [
  {
    id: "small-startup-nextjs",
    label: "Small Startup (Next.js App Router)",
    file: path.join(ROOT, "benchmarks", "fixtures", "small-startup-nextjs.md"),
  },
  {
    id: "medium-rust-backend",
    label: "Medium Backend (Rust Axum + Postgres)",
    file: path.join(ROOT, "benchmarks", "fixtures", "medium-rust-backend.md"),
  },
  {
    id: "large-polyglot-monorepo",
    label: "Large Enterprise Polyglot Monorepo",
    file: path.join(ROOT, "benchmarks", "fixtures", "large-polyglot-monorepo.md"),
  },
  {
    id: "real-ptechstack-readme",
    label: "Real Repo Document (Ptechstack README.md)",
    file: path.join(ROOT, "README.md"),
  },
];

const tmpBase = fs.mkdtempSync(path.join(os.tmpdir(), "ptechstack-bench-"));

try {
  // 1. Token Reduction Benchmark (import --dry-run across 4 realistic corpora)
  const importResults = [];
  for (const fx of FIXTURES) {
    const raw = fs.readFileSync(fx.file, "utf8");
    const rawTokens = estimateTokens(raw);
    if (supportsImport) {
      const m = measureOp(bin, ["import", fx.file, "--dry-run", "--json"], tmpBase, runsPerOp);
      const parsed = JSON.parse(m.stdout);
      const before = parsed.before_tokens ?? rawTokens;
      const after = parsed.after_tokens ?? 0;
      const pct = parsed.savings_percent ?? 0;
      const skillsCount = parsed.skills_extracted ?? (Array.isArray(parsed.skills) ? parsed.skills.length : 0);
      importResults.push({
        label: fx.label,
        skillsExtracted: skillsCount,
        beforeTokens: before,
        afterTokens: after,
        savingsPct: Number(pct.toFixed(1)),
        medianMs: m.medianMs,
      });
    } else {
      importResults.push({
        label: fx.label,
        skillsExtracted: 0,
        beforeTokens: rawTokens,
        afterTokens: rawTokens,
        savingsPct: 0,
        medianMs: 0,
      });
    }
  }

  // 2. Live Workspace Sync, Budget, Eval, Adapter Parity & Handoff Latency Benchmark
  const wsDir = path.join(tmpBase, "workspace");
  fs.mkdirSync(wsDir, { recursive: true });
  runCli(bin, ["init", "--path", wsDir, "--name", "bench-workspace", "--from-registry", path.join(ROOT, "registry")], wsDir);

  // Add declarative custom adapter (Cline) to benchmark 7 built-in + 1 custom adapter
  const customDir = path.join(wsDir, ".ptechstack", "adapters");
  fs.mkdirSync(customDir, { recursive: true });
  fs.copyFileSync(
    path.join(ROOT, "examples", "custom-adapters", "cline.yaml"),
    path.join(customDir, "cline.yaml")
  );

  const validateBench = measureOp(bin, ["validate", "--path", wsDir], wsDir, runsPerOp);
  const syncBench = measureOp(bin, ["sync", "--compact", "--path", wsDir], wsDir, runsPerOp);
  const budgetBench = measureOp(bin, ["budget", "--path", wsDir, "--json"], wsDir, runsPerOp);
  const evalBench = measureOp(bin, ["eval", "--path", wsDir, "--json"], wsDir, runsPerOp);

  const budgetData = JSON.parse(budgetBench.stdout);
  const evalData = JSON.parse(evalBench.stdout);

  // Check synced adapter outputs across all 7 built-in + 1 custom adapter
  const adapterFiles = [
    { name: "Claude Code", path: "CLAUDE.md" },
    { name: "Gemini CLI", path: "GEMINI.md" },
    { name: "OpenAI Codex", path: "AGENTS.md" },
    { name: "ChatGPT Web", path: ".ptechstack/chatgpt/PROJECT_INSTRUCTIONS.md" },
    { name: "Cursor", path: ".cursor/rules/ptechstack-core.mdc" },
    { name: "GitHub Copilot", path: ".github/copilot-instructions.md" },
    { name: "Windsurf", path: ".windsurf/rules/ptechstack-core.md" },
    { name: "Cline (Custom YAML)", path: ".clinerules/00-ptechstack-core.md" },
  ].map((a) => {
    const abs = path.join(wsDir, a.path);
    const exists = fs.existsSync(abs);
    const content = exists ? fs.readFileSync(abs, "utf8") : "";
    return {
      ...a,
      exists,
      bytes: Buffer.byteLength(content, "utf8"),
      tokens: estimateTokens(content),
    };
  });

  // Handoff benchmark
  let handoffBench = null;
  if (supportsHandoff) {
    runCli(
      bin,
      [
        "task",
        "create",
        "--id",
        "TASK-BENCH-1",
        "--title",
        "Benchmark cross-AI handoff",
        "--objective",
        "Measure typed bounded handoff packet size and latency",
        "--path",
        wsDir,
      ],
      wsDir
    );
    const hb = measureOp(
      bin,
      [
        "handoff",
        "--task",
        "TASK-BENCH-1",
        "--from",
        "claude-code",
        "--to",
        "gemini-cli",
        "--max-tokens",
        "2000",
        "--path",
        wsDir,
        "--json",
      ],
      wsDir,
      runsPerOp
    );
    const packet = JSON.parse(hb.stdout);
    handoffBench = {
      medianMs: hb.medianMs,
      estimatedTokens: packet.estimated_tokens,
      maxTokens: 2000,
    };
  }

  const report = {
    generatedAt: new Date().toISOString().slice(0, 10),
    cliVersion: version,
    platform: `${os.platform()} ${os.arch()}`,
    cpu: os.cpus()[0]?.model || "unknown",
    runsPerOperation: runsPerOp,
    importBenchmarks: importResults,
    workspaceBenchmarks: {
      monolithicBaselineTokens: budgetData.monolithic_baseline_tokens,
      alwaysOnAvgTokens: budgetData.average_always_on_tokens,
      lazySkillTokens: budgetData.total_lazy_skill_tokens,
      savingsPercent: Number((budgetData.estimated_savings_percent || 0).toFixed(1)),
      evalScore: evalData.total_score,
      evalGrade: evalData.grade,
      latencyMs: {
        validate: validateBench.medianMs,
        syncCompact: syncBench.medianMs,
        budget: budgetBench.medianMs,
        eval: evalBench.medianMs,
        handoff: handoffBench ? handoffBench.medianMs : null,
      },
      handoffTokens: handoffBench ? handoffBench.estimatedTokens : null,
    },
    adapters: adapterFiles,
  };

  // Format docs/BENCHMARKS.md
  const importRows = report.importBenchmarks
    .map(
      (r) =>
        `| ${r.label} | ${r.skillsExtracted} | ~${r.beforeTokens.toLocaleString("en-US")} | ~${r.afterTokens.toLocaleString("en-US")} | **${r.savingsPct.toFixed(1)}%** | ${r.medianMs} ms |`
    )
    .join("\n");

  const adapterRows = report.adapters
    .map(
      (a) =>
        `| **${a.name}** | \`${a.path}\` | ${a.exists ? "Synced" : "Not present"} | ${a.bytes} B | ~${a.tokens} tok |`
    )
    .join("\n");

  const wb = report.workspaceBenchmarks;
  const savedPerTurn = Math.max(0, wb.monolithicBaselineTokens - wb.alwaysOnAvgTokens);
  const monthlyTokens5Devs = savedPerTurn * 80 * 22 * 5;
  const sonnetYearly = Math.round((monthlyTokens5Devs * 12 * 3.0) / 1_000_000);
  const gpt4oYearly = Math.round((monthlyTokens5Devs * 12 * 2.5) / 1_000_000);
  const geminiYearly = Math.round((monthlyTokens5Devs * 12 * 1.25) / 1_000_000);

  const md = `# Ptechstack Reproducible Benchmarks

> **Measured with**: \`${report.cliVersion}\` · **Date**: \`${report.generatedAt}\` · **Environment**: \`${report.platform}\` (\`${report.cpu}\`) · **Iterations**: median of ${report.runsPerOperation} runs
>
> Reproduce these exact numbers on your own machine anytime:
> \`\`\`bash
> node scripts/run-benchmark.mjs --write-doc
> \`\`\`

---

## 1. Monolithic Rule Import Benchmark (\`ptechstack import --dry-run\`)

Compares always-on input tokens per chat turn **before** vs. **after** splitting monolithic \`CLAUDE.md\` / \`AGENTS.md\` rule files into Progressive Disclosure lazy-loaded \`SKILL.md\` modules across 4 real/realistic fixtures under [\`benchmarks/fixtures/\`](../benchmarks/fixtures/):

| Corpus / Fixture | Lazy Skills Extracted | Before (Always-On) | After (Compact Index) | Always-On Savings | Median Latency |
| --- | :---: | :---: | :---: | :---: | :---: |
${importRows}

---

## 2. Core Registry Sync, Latency & Evaluation Benchmark

Measured on a fresh workspace initialized with Ptechstack's built-in 5-skill core registry + 1 declarative custom adapter (\`cline.yaml\`):

| Operation | Median Latency (${report.runsPerOperation} runs) | Measured Output |
| --- | :---: | --- |
| \`ptechstack validate\` | **${wb.latencyMs.validate} ms** | All core skills, workflows & policies validated |
| \`ptechstack sync --compact\` | **${wb.latencyMs.syncCompact} ms** | Compiled all synced AI platforms + custom YAML adapter |
| \`ptechstack budget --json\` | **${wb.latencyMs.budget} ms** | **~${wb.monolithicBaselineTokens.toLocaleString("en-US")} → ~${wb.alwaysOnAvgTokens} tokens/turn (${wb.savingsPercent.toFixed(1)}% saved)** |
| \`ptechstack eval --json\` | **${wb.latencyMs.eval} ms** | **Grade ${wb.evalGrade} (${wb.evalScore}/100)** |
${wb.latencyMs.handoff !== null ? `| \`ptechstack handoff --json\` | **${wb.latencyMs.handoff} ms** | Typed packet **~${wb.handoffTokens} tokens** (capped at 2,000, anchored to \`pinned_commit_sha\`) |` : ""}

---

## 3. Multi-AI Adapter Compatibility & Footprint Matrix

Exact root index size written by a single \`ptechstack sync --compact\` call:

| AI Platform | Generated Root Index | Status | Size | Always-On Tokens |
| --- | --- | :---: | :---: | :---: |
${adapterRows}

---

## 4. Estimated API Cost Impact (Transparent Assumptions)

Based on the core workspace savings (**${savedPerTurn.toLocaleString("en-US")} tokens saved/turn**), for a **5-developer team** averaging **80 AI turns/dev/day** across **22 workdays/month** (${(monthlyTokens5Devs / 1_000_000).toFixed(1)}M input tokens/month avoided):

| Model Input Tier | Rate (per 1M input tokens) | Est. Annual Savings (Uncached Input) |
| --- | :---: | :---: |
| **Claude Sonnet** | \$3.00 | **~\$${sonnetYearly.toLocaleString("en-US")} / year** |
| **OpenAI GPT-4o / Codex** | \$2.50 | **~\$${gpt4oYearly.toLocaleString("en-US")} / year** |
| **Gemini Pro** | \$1.25 | **~\$${geminiYearly.toLocaleString("en-US")} / year** |

---

## 5. Methodology & Honest Limitations

1. **Deterministic Token Estimator**: Token counts use Ptechstack's built-in heuristic (\`max(ceil(bytes/4), ceil(words*4/3))\`) rather than provider-specific BPE tokenizers (cl100k / o200k / SentencePiece), so exact provider billing may vary by ±5–10%.
2. **Prompt Caching**: Providers offering automatic prompt caching (e.g., Anthropic / OpenAI cached input discounts) reduce raw dollar cost on repeated prefixes, though Progressive Disclosure still reduces context window noise, cache-write cost, and instruction dilution.
3. **What Is NOT Benchmarked Here**: End-to-end LLM task accuracy across different foundation models depends on the chosen model and prompt; this benchmark specifically measures **deterministic CLI latency, always-on token footprint, adapter parity, and bounded handoff packet sizing**.
`;

  if (writeDoc) {
    const outFile = path.join(ROOT, "docs", "BENCHMARKS.md");
    fs.writeFileSync(outFile, md, "utf8");
    console.log(`Wrote reproducible benchmark report to ${outFile}`);
  }

  console.log(JSON.stringify(report, null, 2));
} finally {
  fs.rmSync(tmpBase, { recursive: true, force: true });
}
