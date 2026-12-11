#!/usr/bin/env node
/**
 * Ptechstack Local-First Web Dashboard & REST API Server (v0.5.0)
 * Zero external dependencies — reads live project state (.ptechstack/, registry/, CLAUDE.md/GEMINI.md/AGENTS.md)
 * and serves the 5-screen interactive Web UI + REST API on http://127.0.0.1:4173.
 */

import fs from "node:fs";
import http from "node:http";
import path from "node:path";

const PUBLIC_DIR = path.join(
  path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1")),
  "public"
);

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".svg": "image/svg+xml",
  ".json": "application/json; charset=utf-8",
};

function estimateTokens(text) {
  const trimmed = (text || "").trim();
  if (!trimmed) return 0;
  return Math.max(Math.ceil(trimmed.length / 4), Math.ceil((trimmed.split(/\s+/).length * 4) / 3));
}

function parseFrontmatter(raw) {
  const norm = raw.replace(/\r\n/g, "\n");
  if (!norm.startsWith("---\n")) return { meta: {}, body: norm };
  const end = norm.indexOf("\n---", 4);
  if (end === -1) return { meta: {}, body: norm };
  const yamlBlock = norm.slice(4, end);
  const body = norm.slice(end + 4).trim();
  const meta = {};
  for (const line of yamlBlock.split("\n")) {
    const m = line.match(/^([a-zA-Z0-9_]+):\s*(.*)$/);
    if (m) meta[m[1]] = m[2].trim();
  }
  return { meta, body };
}

function findRegistryRoots(projectRoot) {
  const roots = [];
  const packsDir = path.join(projectRoot, ".ptechstack", "packs");
  if (fs.existsSync(packsDir)) {
    for (const ent of fs.readdirSync(packsDir, { withFileTypes: true })) {
      if (!ent.isDirectory()) continue;
      const p = path.join(packsDir, ent.name);
      if (fs.existsSync(path.join(p, "skills"))) roots.push({ name: ent.name, dir: p });
      if (fs.existsSync(path.join(p, "registry", "skills"))) {
        roots.push({ name: ent.name, dir: path.join(p, "registry") });
      }
    }
  }
  for (const rel of [path.join(".ptechstack", "registry"), "registry"]) {
    const candidate = path.join(projectRoot, rel);
    if (fs.existsSync(candidate)) roots.push({ name: "local", dir: candidate });
  }
  return roots;
}

function loadSkills(projectRoot) {
  const map = new Map();
  for (const { name: source, dir } of findRegistryRoots(projectRoot)) {
    const skillsDir = path.join(dir, "skills");
    if (!fs.existsSync(skillsDir)) continue;
    for (const ent of fs.readdirSync(skillsDir, { withFileTypes: true })) {
      if (!ent.isDirectory()) continue;
      const sf = path.join(skillsDir, ent.name, "SKILL.md");
      if (!fs.existsSync(sf)) continue;
      const raw = fs.readFileSync(sf, "utf8");
      const { meta, body } = parseFrontmatter(raw);
      const name = meta.name || ent.name;
      map.set(name, {
        name,
        version: meta.version || "0.1.0",
        category: meta.category || "general",
        read_only: meta.read_only === "true",
        description: meta.description || "",
        source,
        estimated_tokens: estimateTokens(raw),
        body,
      });
    }
  }
  return [...map.values()].sort((a, b) => a.name.localeCompare(b.name));
}

function loadWorkflows(projectRoot) {
  const map = new Map();
  for (const { dir } of findRegistryRoots(projectRoot)) {
    const wfDir = path.join(dir, "workflows");
    if (!fs.existsSync(wfDir)) continue;
    for (const file of fs.readdirSync(wfDir)) {
      if (!file.endsWith(".yaml") && !file.endsWith(".yml")) continue;
      const raw = fs.readFileSync(path.join(wfDir, file), "utf8").replace(/\r\n/g, "\n");
      const id = (raw.match(/^id:\s*([a-z0-9-]+)$/m) || [])[1] || file.replace(/\.ya?ml$/, "");
      const version = ((raw.match(/^version:\s*(.+)$/m) || [])[1] || "0.1.0").trim();
      const title = ((raw.match(/^title:\s*(.+)$/m) || [])[1] || id).trim();
      const description = ((raw.match(/^description:\s*(.+)$/m) || [])[1] || "").trim();
      const steps = [...raw.matchAll(/^\s+skill:\s*([a-z0-9-]+)$/gm)].map((m) => m[1]);
      const requireBlock = raw.split(/completion:\s*\n\s+require:/)[1] || "";
      const gates = [...requireBlock.matchAll(/^\s+-\s+([a-z0-9_]+)$/gm)].map((m) => m[1]);
      map.set(id, { id, version, title, description, steps, gates });
    }
  }
  return [...map.values()].sort((a, b) => a.id.localeCompare(b.id));
}

function loadTasks(projectRoot) {
  const runsDir = path.join(projectRoot, ".ptechstack", "runs");
  if (!fs.existsSync(runsDir)) return [];
  const tasks = [];
  for (const file of fs.readdirSync(runsDir)) {
    if (!file.endsWith(".json")) continue;
    try {
      const task = JSON.parse(fs.readFileSync(path.join(runsDir, file), "utf8"));
      const id = task?.contract?.task_id;
      if (!id) continue;
      const evFile = path.join(projectRoot, ".ptechstack", "evidence", `${id}.json`);
      const evidence = fs.existsSync(evFile)
        ? JSON.parse(fs.readFileSync(evFile, "utf8"))
        : null;
      tasks.push({ ...task, evidence });
    } catch {
      // Ignore malformed run JSON
    }
  }
  return tasks.sort((a, b) => (b.updated_at || "").localeCompare(a.updated_at || ""));
}

function walkAssets(dir, projectRoot, out) {
  if (!fs.existsSync(dir)) return;
  for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, ent.name);
    if (ent.isDirectory()) {
      walkAssets(full, projectRoot, out);
    } else if (/\.(md|yaml|json)$/i.test(ent.name)) {
      const content = fs.readFileSync(full, "utf8");
      out.push({
        path: path.relative(projectRoot, full).replace(/\\/g, "/"),
        bytes: Buffer.byteLength(content, "utf8"),
        estimated_tokens: estimateTokens(content),
      });
    }
  }
}

function computeBudget(projectRoot) {
  const alwaysOnFiles = [];
  for (const rel of ["CLAUDE.md", "GEMINI.md", "AGENTS.md"]) {
    const full = path.join(projectRoot, rel);
    if (fs.existsSync(full)) {
      const content = fs.readFileSync(full, "utf8");
      alwaysOnFiles.push({
        path: rel,
        bytes: Buffer.byteLength(content, "utf8"),
        estimated_tokens: estimateTokens(content),
      });
    }
  }
  const lazyAssets = [];
  for (const candidate of [
    path.join(projectRoot, ".ptechstack", "registry", "skills"),
    path.join(projectRoot, "registry", "skills"),
    path.join(projectRoot, ".claude", "skills"),
  ]) {
    walkAssets(candidate, projectRoot, lazyAssets);
    if (lazyAssets.length > 0) break;
  }
  const avgAlwaysOn =
    alwaysOnFiles.length === 0
      ? 377
      : Math.floor(
          alwaysOnFiles.reduce((s, f) => s + f.estimated_tokens, 0) / alwaysOnFiles.length
        );
  const lazyTotal = lazyAssets.reduce((s, f) => s + f.estimated_tokens, 0);
  const baseline = avgAlwaysOn + lazyTotal;
  const savings =
    baseline === 0 ? 0 : Math.round(((baseline - avgAlwaysOn) / baseline) * 1000) / 10;

  return {
    max_always_on_tokens: 800,
    always_on_files: alwaysOnFiles,
    lazy_assets: lazyAssets,
    average_always_on_tokens: avgAlwaysOn,
    total_lazy_skill_tokens: lazyTotal,
    monolithic_baseline_tokens: baseline,
    estimated_savings_percent: savings,
  };
}

function detectAdapters(projectRoot) {
  return [
    {
      id: "claude-code",
      name: "Claude Code",
      category: "Local Agent",
      rules_file: "CLAUDE.md",
      synced: fs.existsSync(path.join(projectRoot, "CLAUDE.md")),
    },
    {
      id: "gemini-cli",
      name: "Gemini CLI",
      category: "Local Agent",
      rules_file: "GEMINI.md",
      synced: fs.existsSync(path.join(projectRoot, "GEMINI.md")),
    },
    {
      id: "codex",
      name: "OpenAI Codex",
      category: "Local Agent",
      rules_file: "AGENTS.md",
      synced: fs.existsSync(path.join(projectRoot, "AGENTS.md")),
    },
    {
      id: "chatgpt-web",
      name: "ChatGPT Web + MCP",
      category: "Remote Assistant",
      rules_file: ".ptechstack/chatgpt/PROJECT_INSTRUCTIONS.md",
      synced: fs.existsSync(
        path.join(projectRoot, ".ptechstack", "chatgpt", "PROJECT_INSTRUCTIONS.md")
      ),
    },
    {
      id: "cursor",
      name: "Cursor",
      category: "Local Agent",
      rules_file: ".cursor/rules/ptechstack-core.mdc",
      synced: fs.existsSync(
        path.join(projectRoot, ".cursor", "rules", "ptechstack-core.mdc")
      ),
    },
    {
      id: "copilot",
      name: "GitHub Copilot",
      category: "Local Agent",
      rules_file: ".github/copilot-instructions.md",
      synced: fs.existsSync(
        path.join(projectRoot, ".github", "copilot-instructions.md")
      ),
    },
    {
      id: "windsurf",
      name: "Windsurf",
      category: "Local Agent",
      rules_file: ".windsurf/rules/ptechstack-core.md",
      synced: fs.existsSync(
        path.join(projectRoot, ".windsurf", "rules", "ptechstack-core.md")
      ),
    },
  ];
}

function readJsonBody(req) {
  return new Promise((resolve, reject) => {
    let body = "";
    req.on("data", (chunk) => {
      body += chunk;
      if (body.length > 1_000_000) reject(new Error("Payload too large"));
    });
    req.on("end", () => {
      try {
        resolve(body.trim() ? JSON.parse(body) : {});
      } catch (err) {
        reject(err);
      }
    });
    req.on("error", reject);
  });
}

function readJsonlRecent(filePath, limit = 30) {
  if (!fs.existsSync(filePath)) return [];
  const items = fs
    .readFileSync(filePath, "utf8")
    .split(/\r?\n/)
    .filter(Boolean)
    .map((line) => {
      try {
        return JSON.parse(line);
      } catch {
        return null;
      }
    })
    .filter(Boolean);
  return items.slice(-limit).reverse();
}

function computeLiveEvaluation(projectRoot) {
  const budget = computeBudget(projectRoot);
  const workflows = loadWorkflows(projectRoot);
  const adapters = detectAdapters(projectRoot);
  const syncedCount = adapters.filter((a) => a.synced).length;

  const tokenScore =
    budget.always_on_files.length === 0
      ? 10
      : budget.estimated_savings_percent >= 70
        ? 30
        : 22;
  const evidenceScore = workflows.length > 0 && workflows.every((w) => w.gates.length > 0) ? 30 : 15;
  const policyScore = findRegistryRoots(projectRoot).some((r) =>
    fs.existsSync(path.join(r.dir, "policies"))
  )
    ? 20
    : 0;
  const parityScore = syncedCount * 5;
  const total = tokenScore + evidenceScore + policyScore + parityScore;
  const grade =
    total >= 90 ? "A" : total >= 80 ? "B" : total >= 70 ? "C" : total >= 60 ? "D" : "F";

  return {
    total_score: total,
    max_score: 100,
    grade,
    dimensions: [
      {
        name: "token_efficiency",
        score: tokenScore,
        max_score: 30,
        summary: `~${budget.average_always_on_tokens} always-on tokens/turn (${budget.estimated_savings_percent.toFixed(1)}% saved)`,
      },
      {
        name: "verification_evidence",
        score: evidenceScore,
        max_score: 30,
        summary: `${workflows.length} gated workflow(s) configured`,
      },
      {
        name: "policy_security_hygiene",
        score: policyScore,
        max_score: 20,
        summary: policyScore > 0 ? "Safety policies active" : "No safety policy detected",
      },
      {
        name: "cross_ai_parity",
        score: parityScore,
        max_score: 20,
        summary: `${syncedCount}/4 AI adapters synced`,
      },
    ],
  };
}

function sendJson(res, status, data) {
  res.writeHead(status, { "Content-Type": "application/json; charset=utf-8" });
  res.end(JSON.stringify(data));
}

const MARKETPLACE_CATALOG = [
  {
    id: "ptechstack-core",
    name: "Ptechstack Core Registry",
    category: "core",
    source: "github:TranNhatPhi/ptechstack",
    subdir: "registry",
    install_cmd: "ptechstack install github:TranNhatPhi/ptechstack --subdir registry",
    description:
      "5 foundational cross-AI skills (feature-planning, TDD, systematic-debugging, code-review, verification-before-completion), 5 workflows, and baseline safety policy.",
    skills: [
      "feature-planning",
      "test-driven-development",
      "systematic-debugging",
      "code-review",
      "verification-before-completion",
    ],
    verified: true,
  },
  {
    id: "ptechstack-claude-pack",
    name: "Ptechstack + Claude Code Pack",
    category: "claude",
    source: "github:TranNhatPhi/ptechstack-claude-pack",
    install_cmd: "ptechstack install github:TranNhatPhi/ptechstack-claude-pack",
    description:
      "Official Claude Code companion pack with subagent read-only review, security audit checklist, and Claude-optimized workflows.",
    skills: ["claude-subagent-review", "security-audit"],
    verified: true,
  },
  {
    id: "ptechstack-nextjs-pack",
    name: "Next.js App Router & TypeScript Pack",
    category: "frontend",
    source: "github:TranNhatPhi/ptechstack-nextjs-pack",
    install_cmd: "ptechstack install github:TranNhatPhi/ptechstack-nextjs-pack",
    description:
      "App Router architecture, Server/Client boundaries, Core Web Vitals & accessibility review skills.",
    skills: ["nextjs-app-router", "frontend-perf-a11y"],
    verified: true,
  },
  {
    id: "ptechstack-python-ai-pack",
    name: "Python AI & LLM Engineering Pack",
    category: "ai-ml",
    source: "github:TranNhatPhi/ptechstack-python-ai-pack",
    install_cmd: "ptechstack install github:TranNhatPhi/ptechstack-python-ai-pack",
    description:
      "Typed Pydantic pipelines, LLM eval harnesses, and cost/latency audit skills for Python AI teams.",
    skills: ["python-llm-pipeline", "llm-eval-cost-review"],
    verified: true,
  },
  {
    id: "ptechstack-rust-pack",
    name: "Rust Systems & Backend Pack",
    category: "rust",
    source: "github:TranNhatPhi/ptechstack-rust-pack",
    install_cmd: "ptechstack install github:TranNhatPhi/ptechstack-rust-pack",
    description:
      "Idiomatic Rust error handling, async Tokio safety, zero-warning Clippy verification, and security audit skills.",
    skills: ["rust-systems-implementation", "rust-clippy-security-review"],
    verified: true,
  },
  {
    id: "ptechstack-pack-template",
    name: "Community Pack Starter Template",
    category: "template",
    source: "github:TranNhatPhi/ptechstack-pack-template",
    install_cmd: "ptechstack install github:TranNhatPhi/ptechstack-pack-template",
    description:
      "Starter GitHub Template Repository to build, validate, and publish your own team Ptechstack skill library.",
    skills: ["pr-summary"],
    verified: true,
  },
];

function listMarketplacePacks(projectRoot, category = "all", query = "") {
  const packsDir = path.join(projectRoot, ".ptechstack", "packs");
  const installedSet = new Set(
    fs.existsSync(packsDir)
      ? fs
          .readdirSync(packsDir, { withFileTypes: true })
          .filter((d) => d.isDirectory())
          .map((d) => d.name)
      : []
  );
  if (fs.existsSync(path.join(projectRoot, "registry", "skills"))) {
    installedSet.add("ptechstack-core");
  }
  const q = query.trim().toLowerCase();
  return MARKETPLACE_CATALOG.filter((p) => {
    if (category && category !== "all" && p.category !== category) return false;
    if (q) {
      const hay = `${p.name} ${p.id} ${p.description} ${p.skills.join(" ")}`.toLowerCase();
      if (!hay.includes(q)) return false;
    }
    return true;
  }).map((p) => ({ ...p, installed: installedSet.has(p.id) }));
}

function loadWorkersAndJobs(projectRoot) {
  const workersDir = path.join(projectRoot, ".ptechstack", "workers");
  const regPath = path.join(workersDir, "registry.json");
  let workers = [];
  if (fs.existsSync(regPath)) {
    try {
      workers = JSON.parse(fs.readFileSync(regPath, "utf8"));
    } catch {
      workers = [];
    }
  }
  const jobsDir = path.join(workersDir, "jobs");
  let jobs = [];
  if (fs.existsSync(jobsDir)) {
    jobs = fs
      .readdirSync(jobsDir)
      .filter((f) => f.endsWith(".json"))
      .map((f) => {
        try {
          return JSON.parse(fs.readFileSync(path.join(jobsDir, f), "utf8"));
        } catch {
          return null;
        }
      })
      .filter(Boolean)
      .sort((a, b) => String(b.created_at || "").localeCompare(String(a.created_at || "")));
  }
  return { workers, jobs };
}

export function startDashboardServer({ projectRoot, port = 4173, host = "127.0.0.1" }) {
  const root = path.resolve(projectRoot);

  const server = http.createServer(async (req, res) => {
    const url = new URL(req.url || "/", `http://${host}:${port}`);
    const pathname = url.pathname;

    try {
      // REST API
      if (req.method === "GET" && pathname === "/api/overview") {
        const skills = loadSkills(root);
        const workflows = loadWorkflows(root);
        const tasks = loadTasks(root);
        const budget = computeBudget(root);
        const adapters = detectAdapters(root);
        return sendJson(res, 200, {
          project_name: path.basename(root),
          counts: {
            skills: skills.length,
            workflows: workflows.length,
            tasks: tasks.length,
            completed: tasks.filter((t) => t.state === "COMPLETED").length,
            waiting_approval: tasks.filter((t) => !t.plan_approved && t.state !== "COMPLETED").length,
          },
          budget,
          adapters,
          routing: [
            { role: "Planner", primary: "ChatGPT Web", secondary: "Claude Code", mode: "Read-Only" },
            { role: "Architect", primary: "Claude Code", secondary: "Gemini CLI", mode: "Read-Only" },
            { role: "Developer", primary: "Claude Code", secondary: "OpenAI Codex", mode: "Isolated Worktree" },
            { role: "Reviewer", primary: "Gemini CLI", secondary: "OpenAI Codex", mode: "Independent RO" },
          ],
        });
      }

      if (req.method === "GET" && pathname === "/api/skills") {
        return sendJson(res, 200, { skills: loadSkills(root) });
      }

      if (req.method === "GET" && pathname === "/api/workflows") {
        return sendJson(res, 200, { workflows: loadWorkflows(root) });
      }

      if (req.method === "GET" && pathname === "/api/budget") {
        return sendJson(res, 200, computeBudget(root));
      }

      if (req.method === "GET" && pathname === "/api/evaluations") {
        const evalDir = path.join(root, ".ptechstack", "evaluations");
        const history = fs.existsSync(evalDir)
          ? fs
              .readdirSync(evalDir)
              .filter((f) => f.endsWith(".json"))
              .map((f) => {
                try {
                  return JSON.parse(fs.readFileSync(path.join(evalDir, f), "utf8"));
                } catch {
                  return null;
                }
              })
              .filter(Boolean)
          : [];
        return sendJson(res, 200, {
          live: computeLiveEvaluation(root),
          history,
        });
      }

      if (req.method === "GET" && pathname === "/api/telemetry") {
        const telDir = path.join(root, ".ptechstack", "telemetry");
        return sendJson(res, 200, {
          audits: readJsonlRecent(path.join(telDir, "audit.jsonl"), 30),
          traces: readJsonlRecent(path.join(telDir, "traces.jsonl"), 30),
        });
      }

      if (req.method === "GET" && pathname === "/api/marketplace") {
        const category = url.searchParams.get("category") || "all";
        const q = url.searchParams.get("q") || "";
        const packs = listMarketplacePacks(root, category, q);
        return sendJson(res, 200, { count: packs.length, packs });
      }

      if (req.method === "POST" && pathname === "/api/marketplace/install") {
        const body = await readJsonBody(req);
        const packId = String(body.id || "").trim();
        const pack = MARKETPLACE_CATALOG.find((p) => p.id === packId);
        if (!pack) {
          return sendJson(res, 404, { error: `Marketplace pack '${packId}' not found` });
        }
        const dest = path.join(root, ".ptechstack", "packs", pack.id);
        fs.mkdirSync(dest, { recursive: true });
        const localExample = path.join(
          root,
          pack.id === "ptechstack-pack-template"
            ? path.join("examples", "community-pack-template")
            : pack.id === "ptechstack-core"
              ? "registry"
              : path.join("examples", pack.id)
        );
        let sourceMode = "manifest_stub";
        if (fs.existsSync(localExample)) {
          fs.cpSync(localExample, dest, { recursive: true, force: true });
          sourceMode = "local_bundled_pack";
        } else {
          fs.writeFileSync(
            path.join(dest, "ptechstack-pack.yaml"),
            `id: ${pack.id}\nname: ${pack.name}\nversion: 0.9.0\nsource: ${pack.source}\n`,
            "utf8"
          );
        }
        return sendJson(res, 200, {
          installed: true,
          pack: { ...pack, installed: true },
          source_mode: sourceMode,
          next_cli: `${pack.install_cmd} && ptechstack sync --compact`,
        });
      }

      if (req.method === "GET" && pathname === "/api/workers") {
        return sendJson(res, 200, loadWorkersAndJobs(root));
      }

      if (req.method === "GET" && pathname === "/api/tasks") {
        return sendJson(res, 200, { tasks: loadTasks(root) });
      }

      if (req.method === "POST" && pathname === "/api/tasks") {
        const body = await readJsonBody(req);
        const taskId = String(body.task_id || "").trim();
        const title = String(body.title || "").trim();
        const objective = String(body.objective || "").trim();
        if (!taskId || !title || !objective) {
          return sendJson(res, 400, { error: "task_id, title, and objective are required" });
        }
        if (!/^[A-Za-z0-9_-]+$/.test(taskId)) {
          return sendJson(res, 400, { error: "task_id may only contain letters, digits, '-' and '_'" });
        }
        const tier = body.tier || "standard";
        const workflow_id = tier === "quick" ? "tdd-implementation" : "feature-development";
        const now = new Date().toISOString();
        const run = {
          contract: {
            task_id: taskId,
            project_id: path.basename(root),
            workflow_id,
            title,
            objective,
            constraints: Array.isArray(body.constraints) ? body.constraints : [],
            acceptance_criteria:
              Array.isArray(body.acceptance_criteria) && body.acceptance_criteria.length > 0
                ? body.acceptance_criteria
                : ["All acceptance criteria verified with automated tests"],
            verification: ["unit_tests", "code_review"],
          },
          state: "WAITING_APPROVAL",
          plan_approved: false,
          reproduction_confirmed: false,
          created_at: now,
          updated_at: now,
          history: ["CREATED", "PLANNING", "WAITING_APPROVAL"],
          assignments: [],
          events: [
            {
              timestamp: now,
              actor: "dashboard",
              event_type: "task_created",
              message: `Created task '${title}' (${taskId}) via Web Dashboard`,
            },
          ],
        };
        const runsDir = path.join(root, ".ptechstack", "runs");
        fs.mkdirSync(runsDir, { recursive: true });
        fs.writeFileSync(path.join(runsDir, `${taskId}.json`), JSON.stringify(run, null, 2), "utf8");
        return sendJson(res, 201, { task: run });
      }

      const approveMatch = pathname.match(/^\/api\/tasks\/([A-Za-z0-9_-]+)\/approve$/);
      if (req.method === "POST" && approveMatch) {
        const taskId = approveMatch[1];
        const runFile = path.join(root, ".ptechstack", "runs", `${taskId}.json`);
        if (!fs.existsSync(runFile)) {
          return sendJson(res, 404, { error: `Task '${taskId}' not found` });
        }
        const run = JSON.parse(fs.readFileSync(runFile, "utf8"));
        const now = new Date().toISOString();
        run.plan_approved = true;
        run.updated_at = now;
        if (run.state === "WAITING_APPROVAL" || run.state === "CREATED") {
          run.state = "IMPLEMENTING";
        }
        run.history = Array.isArray(run.history) ? run.history : [];
        run.history.push("PLAN_APPROVED");
        run.events = Array.isArray(run.events) ? run.events : [];
        run.events.push({
          timestamp: now,
          actor: "human",
          event_type: "plan_approved",
          message: "Human approved plan via Web Dashboard",
        });
        fs.writeFileSync(runFile, JSON.stringify(run, null, 2), "utf8");
        return sendJson(res, 200, { task: run });
      }

      // Static Dashboard UI assets
      const cleanRel = pathname === "/" ? "index.html" : pathname.replace(/^\/+/, "");
      const safePath = path.resolve(PUBLIC_DIR, cleanRel);
      if (!safePath.startsWith(PUBLIC_DIR) || !fs.existsSync(safePath) || fs.statSync(safePath).isDirectory()) {
        res.writeHead(404, { "Content-Type": "text/plain; charset=utf-8" });
        res.end("Not found");
        return;
      }
      const ext = path.extname(safePath).toLowerCase();
      res.writeHead(200, { "Content-Type": MIME[ext] || "application/octet-stream" });
      fs.createReadStream(safePath).pipe(res);
    } catch (err) {
      sendJson(res, 500, { error: err.message });
    }
  });

  return new Promise((resolve) => {
    server.listen(port, host, () => resolve(server));
  });
}

const isDirect =
  process.argv[1] &&
  path.resolve(process.argv[1]) ===
    path.resolve(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1"));

if (isDirect) {
  const argv = process.argv.slice(2);
  const flag = (k, def) => {
    const i = argv.indexOf(k);
    return i !== -1 && argv[i + 1] ? argv[i + 1] : def;
  };
  const projectRoot = flag("--path", process.cwd());
  const port = Number(flag("--port", "4173"));
  const host = flag("--host", "127.0.0.1");
  startDashboardServer({ projectRoot, port, host }).then(() => {
    console.log(
      `Ptechstack Web Dashboard running at http://${host}:${port} (workspace=${path.resolve(projectRoot)})`
    );
  });
}
