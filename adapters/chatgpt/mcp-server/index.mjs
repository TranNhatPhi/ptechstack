#!/usr/bin/env node
/**
 * Ptechstack MCP Server (v0.4.0) — Zero-dependency Dual-Transport (stdio + HTTP)
 * Works natively with Claude Code, Claude Desktop, Gemini CLI, Codex, Cursor,
 * and ChatGPT Web Custom MCP Connectors (--http --port 8787).
 */

import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import readline from "node:readline";

export const MCP_PROTOCOL_VERSION = "2024-11-05";
export const SERVER_NAME = "ptechstack-mcp";
export const SERVER_VERSION = "1.5.0";

export const TOOLS = [
  {
    name: "ptechstack.get_project_context",
    description:
      "Return compact Progressive Disclosure project context (rules, skill index, workflows, policies) without preloading full skill bodies.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
  },
  {
    name: "ptechstack.search_skills",
    description:
      "Search available Ptechstack skills by keyword or name and lazily return matching SKILL.md bodies on demand.",
    inputSchema: {
      type: "object",
      properties: {
        query: { type: "string", description: "Skill name or keyword" },
        include_body: { type: "boolean", default: true },
      },
      additionalProperties: false,
    },
  },
  {
    name: "ptechstack.get_workflow",
    description:
      "Retrieve a workflow definition including ordered steps, roles, approval gates, and completion requirements.",
    inputSchema: {
      type: "object",
      required: ["workflow_id"],
      properties: { workflow_id: { type: "string" } },
      additionalProperties: false,
    },
  },
  {
    name: "ptechstack.get_token_budget",
    description:
      "Audit always-on rule files (CLAUDE.md, GEMINI.md, AGENTS.md) vs lazy-loaded skill assets and report per-turn input token savings.",
    inputSchema: {
      type: "object",
      properties: { max_always_on: { type: "integer", default: 800 } },
      additionalProperties: false,
    },
  },
  {
    name: "ptechstack.create_task",
    description:
      "Create a Ptechstack Task Contract and compact Markdown Task Packet under .ptechstack/runs/.",
    inputSchema: {
      type: "object",
      required: ["task_id", "title", "objective"],
      properties: {
        task_id: { type: "string" },
        title: { type: "string" },
        objective: { type: "string" },
        tier: { type: "string", enum: ["quick", "standard", "strict"], default: "standard" },
        constraints: { type: "array", items: { type: "string" } },
        acceptance_criteria: { type: "array", items: { type: "string" } },
      },
      additionalProperties: false,
    },
  },
  {
    name: "ptechstack.get_task_status",
    description:
      "Inspect a task's lifecycle state, plan approval, assignments, and evidence report (or list all tasks if task_id is omitted).",
    inputSchema: {
      type: "object",
      properties: { task_id: { type: "string" } },
      additionalProperties: false,
    },
  },
  {
    name: "ptechstack.submit_review",
    description:
      "Record an independent read-only review verdict (approved, needs_revision, or blocked) into the task's evidence report.",
    inputSchema: {
      type: "object",
      required: ["task_id", "verdict", "summary"],
      properties: {
        task_id: { type: "string" },
        verdict: { type: "string", enum: ["approved", "needs_revision", "blocked"] },
        summary: { type: "string" },
        reviewer_provider: { type: "string" },
      },
      additionalProperties: false,
    },
  },
  {
    name: "ptechstack.get_handoff_packet",
    description:
      "Return a typed, token-bounded cross-AI handoff packet (goal, pinned_commit_sha, check results, next_action) on demand without paying for transcript history.",
    inputSchema: {
      type: "object",
      required: ["task_id"],
      properties: {
        task_id: { type: "string" },
        from_provider: { type: "string", default: "claude-code" },
        to_provider: { type: "string", default: "gemini-cli" },
        max_tokens: { type: "integer", default: 2000 },
      },
      additionalProperties: false,
    },
  },
];

function estimateTokens(text) {
  const trimmed = (text || "").trim();
  if (!trimmed) return 0;
  const charEst = Math.ceil(trimmed.length / 4);
  const wordEst = Math.ceil((trimmed.split(/\s+/).length * 4) / 3);
  return Math.max(charEst, wordEst);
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
      if (fs.existsSync(path.join(p, "skills"))) roots.push(p);
      if (fs.existsSync(path.join(p, "registry", "skills"))) roots.push(path.join(p, "registry"));
    }
  }
  for (const rel of [path.join(".ptechstack", "registry"), "registry"]) {
    const candidate = path.join(projectRoot, rel);
    if (fs.existsSync(candidate)) roots.push(candidate);
  }
  return roots;
}

function loadSkills(projectRoot) {
  const map = new Map();
  for (const root of findRegistryRoots(projectRoot)) {
    const skillsDir = path.join(root, "skills");
    if (!fs.existsSync(skillsDir)) continue;
    for (const ent of fs.readdirSync(skillsDir, { withFileTypes: true })) {
      if (!ent.isDirectory()) continue;
      const sf = path.join(skillsDir, ent.name, "SKILL.md");
      if (!fs.existsSync(sf)) continue;
      const { meta, body } = parseFrontmatter(fs.readFileSync(sf, "utf8"));
      const name = meta.name || ent.name;
      map.set(name, {
        name,
        version: meta.version || "0.1.0",
        read_only: meta.read_only === "true",
        description: meta.description || "",
        body,
      });
    }
  }
  return [...map.values()].sort((a, b) => a.name.localeCompare(b.name));
}

function loadWorkflows(projectRoot) {
  const map = new Map();
  for (const root of findRegistryRoots(projectRoot)) {
    const wfDir = path.join(root, "workflows");
    if (!fs.existsSync(wfDir)) continue;
    for (const file of fs.readdirSync(wfDir)) {
      if (!file.endsWith(".yaml") && !file.endsWith(".yml")) continue;
      const raw = fs.readFileSync(path.join(wfDir, file), "utf8").replace(/\r\n/g, "\n");
      const id = (raw.match(/^id:\s*([a-z0-9-]+)$/m) || [])[1] || file.replace(/\.ya?ml$/, "");
      const version = (raw.match(/^version:\s*(.+)$/m) || [])[1] || "0.1.0";
      const steps = [...raw.matchAll(/^\s+skill:\s*([a-z0-9-]+)$/gm)].map((m) => m[1]);
      map.set(id, { id, version: version.trim(), steps, raw });
    }
  }
  return [...map.values()].sort((a, b) => a.id.localeCompare(b.id));
}

function loadPolicies(projectRoot) {
  const ids = new Set();
  for (const root of findRegistryRoots(projectRoot)) {
    const polDir = path.join(root, "policies");
    if (!fs.existsSync(polDir)) continue;
    for (const file of fs.readdirSync(polDir)) {
      if (!file.endsWith(".yaml") && !file.endsWith(".yml")) continue;
      const raw = fs.readFileSync(path.join(polDir, file), "utf8");
      const id = (raw.match(/^id:\s*([a-z0-9-]+)$/m) || [])[1] || file.replace(/\.ya?ml$/, "");
      ids.add(id);
    }
  }
  return [...ids].sort();
}

function walkSkillAssetTokens(dir, projectRoot, out) {
  if (!fs.existsSync(dir)) return;
  for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, ent.name);
    if (ent.isDirectory()) {
      walkSkillAssetTokens(full, projectRoot, out);
    } else if (/\.(md|yaml|json)$/i.test(ent.name)) {
      const content = fs.readFileSync(full, "utf8");
      out.push({
        path: path.relative(projectRoot, full),
        bytes: Buffer.byteLength(content, "utf8"),
        estimated_tokens: estimateTokens(content),
      });
    }
  }
}

export function createMcpHandler(projectRoot) {
  const root = path.resolve(projectRoot);

  function executeTool(name, args = {}) {
    switch (name) {
      case "ptechstack.get_project_context": {
        const skills = loadSkills(root).map(({ body: _b, ...index }) => index);
        const workflows = loadWorkflows(root).map(({ raw: _r, ...wf }) => wf);
        const policies = loadPolicies(root);
        return {
          project_root: path.basename(root),
          skills_index: skills,
          workflows,
          policies,
        };
      }

      case "ptechstack.search_skills": {
        const q = (args.query || "").toLowerCase();
        const includeBody = args.include_body !== false;
        const matched = loadSkills(root)
          .filter(
            (s) =>
              !q ||
              s.name.toLowerCase().includes(q) ||
              s.description.toLowerCase().includes(q)
          )
          .map((s) => (includeBody ? s : { ...s, body: undefined }));
        return { count: matched.length, skills: matched };
      }

      case "ptechstack.get_workflow": {
        if (!args.workflow_id) throw new Error("Missing required argument: workflow_id");
        const wf = loadWorkflows(root).find((w) => w.id === args.workflow_id);
        if (!wf) throw new Error(`Workflow '${args.workflow_id}' not found`);
        return wf;
      }

      case "ptechstack.get_token_budget": {
        const maxAlwaysOn = Number(args.max_always_on || 800);
        const alwaysOnFiles = [];
        for (const rel of [
          "CLAUDE.md",
          "GEMINI.md",
          "AGENTS.md",
          path.join(".cursor", "rules", "ptechstack-core.mdc"),
          path.join(".github", "copilot-instructions.md"),
          path.join(".windsurf", "rules", "ptechstack-core.md"),
        ]) {
          const full = path.join(root, rel);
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
          path.join(root, ".ptechstack", "registry", "skills"),
          path.join(root, "registry", "skills"),
          path.join(root, ".claude", "skills"),
        ]) {
          walkSkillAssetTokens(candidate, root, lazyAssets);
          if (lazyAssets.length > 0) break;
        }
        const avgAlwaysOn =
          alwaysOnFiles.length === 0
            ? 0
            : Math.floor(
                alwaysOnFiles.reduce((s, f) => s + f.estimated_tokens, 0) / alwaysOnFiles.length
              );
        const lazyTotal = lazyAssets.reduce((s, f) => s + f.estimated_tokens, 0);
        const baseline = avgAlwaysOn + lazyTotal;
        const savings =
          baseline === 0 ? 0 : Math.round(((baseline - avgAlwaysOn) / baseline) * 1000) / 10;
        return {
          max_always_on_tokens: maxAlwaysOn,
          always_on_files: alwaysOnFiles,
          lazy_skill_file_count: lazyAssets.length,
          average_always_on_tokens: avgAlwaysOn,
          total_lazy_skill_tokens: lazyTotal,
          monolithic_baseline_tokens: baseline,
          estimated_savings_percent: savings,
        };
      }

      case "ptechstack.create_task": {
        const { task_id, title, objective } = args;
        if (!task_id || !title || !objective) {
          throw new Error("Missing required arguments: task_id, title, objective");
        }
        const tier = args.tier || "standard";
        const workflow_id = tier === "quick" ? "tdd-implementation" : "feature-development";
        const now = new Date().toISOString();
        const run = {
          contract: {
            task_id,
            project_id: path.basename(root),
            workflow_id,
            title,
            objective,
            constraints: Array.isArray(args.constraints) ? args.constraints : [],
            acceptance_criteria:
              Array.isArray(args.acceptance_criteria) && args.acceptance_criteria.length > 0
                ? args.acceptance_criteria
                : ["All acceptance criteria verified with automated tests"],
            verification: ["unit_tests", "code_review"],
          },
          state: "CREATED",
          plan_approved: false,
          reproduction_confirmed: false,
          created_at: now,
          updated_at: now,
          history: ["CREATED"],
          assignments: [],
          events: [
            {
              timestamp: now,
              actor: "mcp",
              event_type: "task_created",
              message: `Created task '${title}' (${task_id}) via MCP`,
            },
          ],
        };
        const runsDir = path.join(root, ".ptechstack", "runs");
        fs.mkdirSync(runsDir, { recursive: true });
        const runFile = path.join(runsDir, `${task_id}.json`);
        fs.writeFileSync(runFile, JSON.stringify(run, null, 2), "utf8");
        return { task_id, state: run.state, workflow_id, run_file: runFile };
      }

      case "ptechstack.get_task_status": {
        const runsDir = path.join(root, ".ptechstack", "runs");
        if (args.task_id) {
          const runFile = path.join(runsDir, `${args.task_id}.json`);
          if (!fs.existsSync(runFile)) throw new Error(`Task '${args.task_id}' not found`);
          const task = JSON.parse(fs.readFileSync(runFile, "utf8"));
          const evFile = path.join(root, ".ptechstack", "evidence", `${args.task_id}.json`);
          const evidence = fs.existsSync(evFile)
            ? JSON.parse(fs.readFileSync(evFile, "utf8"))
            : null;
          return { task, evidence };
        }
        if (!fs.existsSync(runsDir)) return { count: 0, tasks: [] };
        const tasks = fs
          .readdirSync(runsDir)
          .filter((f) => f.endsWith(".json"))
          .map((f) => JSON.parse(fs.readFileSync(path.join(runsDir, f), "utf8")));
        return { count: tasks.length, tasks };
      }

      case "ptechstack.submit_review": {
        const { task_id, verdict, summary } = args;
        if (!task_id || !verdict || !summary) {
          throw new Error("Missing required arguments: task_id, verdict, summary");
        }
        if (!["approved", "needs_revision", "blocked"].includes(verdict)) {
          throw new Error(`Invalid verdict '${verdict}'`);
        }
        const reviewer = args.reviewer_provider || "mcp-reviewer";
        const evDir = path.join(root, ".ptechstack", "evidence");
        fs.mkdirSync(evDir, { recursive: true });
        const evFile = path.join(evDir, `${task_id}.json`);
        const existing = fs.existsSync(evFile)
          ? JSON.parse(fs.readFileSync(evFile, "utf8"))
          : {
              task_id,
              generated_at: new Date().toISOString(),
              tests_passed: false,
              lint_passed: false,
              review_verdict: null,
              checks: [],
              notes: [],
            };
        existing.review_verdict = verdict;
        existing.generated_at = new Date().toISOString();
        existing.notes.push(`[${reviewer}] ${verdict}: ${summary}`);
        if (existing.checks.length === 0) {
          existing.checks.push({
            name: "independent-review",
            command: `mcp:${reviewer}`,
            exit_code: verdict === "approved" ? 0 : 1,
            passed: verdict === "approved",
            duration_ms: 0,
            output_excerpt: summary,
          });
        }
        fs.writeFileSync(evFile, JSON.stringify(existing, null, 2), "utf8");
        return { task_id, review_verdict: verdict, evidence_file: evFile };
      }

      case "ptechstack.get_handoff_packet": {
        const { task_id } = args;
        if (!task_id) throw new Error("Missing required argument: task_id");
        const runFile = path.join(root, ".ptechstack", "runs", `${task_id}.json`);
        if (!fs.existsSync(runFile)) throw new Error(`Task '${task_id}' not found`);
        const task = JSON.parse(fs.readFileSync(runFile, "utf8"));
        const evFile = path.join(root, ".ptechstack", "evidence", `${task_id}.json`);
        const evidence = fs.existsSync(evFile) ? JSON.parse(fs.readFileSync(evFile, "utf8")) : null;
        return {
          task_id,
          title: task.contract?.title || "",
          state: task.state,
          from_provider: args.from_provider || "claude-code",
          to_provider: args.to_provider || "gemini-cli",
          pinned_commit_sha: task.contract?.pinned_commit_sha || null,
          objective: task.contract?.objective || "",
          constraints: task.contract?.constraints || [],
          acceptance_criteria: task.contract?.acceptance_criteria || [],
          tests_passed: evidence ? Boolean(evidence.tests_passed) : null,
          review_verdict: evidence?.review_verdict || null,
          next_action:
            task.state === "COMPLETED"
              ? "Task is completed with recorded evidence."
              : `Continue task ${task_id} from state ${task.state} and record verification evidence.`,
          generated_at: new Date().toISOString(),
        };
      }

      default:
        throw Object.assign(new Error(`Unknown tool: ${name}`), { rpcCode: -32602 });
    }
  }

  return function handleMessage(req) {
    const method = req?.method || "";
    const hasId = Object.prototype.hasOwnProperty.call(req || {}, "id");
    if (!hasId && method.startsWith("notifications/")) return null;
    const id = hasId ? req.id : null;

    try {
      if (method === "initialize") {
        return {
          jsonrpc: "2.0",
          id,
          result: {
            protocolVersion: MCP_PROTOCOL_VERSION,
            capabilities: { tools: {} },
            serverInfo: { name: SERVER_NAME, version: SERVER_VERSION },
          },
        };
      }
      if (method === "ping") {
        return { jsonrpc: "2.0", id, result: {} };
      }
      if (method === "tools/list") {
        return { jsonrpc: "2.0", id, result: { tools: TOOLS } };
      }
      if (method === "tools/call") {
        const toolName = req.params?.name;
        if (!toolName) {
          return {
            jsonrpc: "2.0",
            id,
            error: { code: -32602, message: "Missing tool name" },
          };
        }
        try {
          const data = executeTool(toolName, req.params?.arguments || {});
          return {
            jsonrpc: "2.0",
            id,
            result: {
              content: [{ type: "text", text: JSON.stringify(data, null, 2) }],
              isError: false,
            },
          };
        } catch (err) {
          if (err.rpcCode) {
            return { jsonrpc: "2.0", id, error: { code: err.rpcCode, message: err.message } };
          }
          return {
            jsonrpc: "2.0",
            id,
            result: {
              content: [{ type: "text", text: err.message }],
              isError: true,
            },
          };
        }
      }
      return {
        jsonrpc: "2.0",
        id,
        error: { code: -32601, message: `Method not found: ${method}` },
      };
    } catch (err) {
      return {
        jsonrpc: "2.0",
        id,
        error: { code: -32603, message: err.message },
      };
    }
  };
}

export function startHttpServer({ projectRoot, port = 8787, host = "127.0.0.1", token = "" }) {
  const handle = createMcpHandler(projectRoot);
  const server = http.createServer((req, res) => {
    res.setHeader("Access-Control-Allow-Origin", "*");
    res.setHeader("Access-Control-Allow-Headers", "Content-Type, Authorization");
    res.setHeader("Access-Control-Allow-Methods", "GET, POST, OPTIONS");

    if (req.method === "OPTIONS") {
      res.writeHead(204);
      res.end();
      return;
    }

    if (req.method === "GET" && req.url === "/health") {
      res.writeHead(200, { "Content-Type": "application/json" });
      res.end(JSON.stringify({ status: "ok", server: SERVER_NAME, version: SERVER_VERSION }));
      return;
    }

    if (token) {
      const auth = req.headers.authorization || "";
      if (auth !== `Bearer ${token}`) {
        res.writeHead(401, { "Content-Type": "application/json" });
        res.end(JSON.stringify({ error: "Unauthorized" }));
        return;
      }
    }

    if (req.method === "POST" && (req.url === "/mcp" || req.url === "/")) {
      let body = "";
      req.on("data", (chunk) => {
        body += chunk;
      });
      req.on("end", () => {
        try {
          const parsed = JSON.parse(body);
          const response = handle(parsed);
          if (response === null) {
            res.writeHead(202);
            res.end();
            return;
          }
          res.writeHead(200, { "Content-Type": "application/json" });
          res.end(JSON.stringify(response));
        } catch (err) {
          res.writeHead(400, { "Content-Type": "application/json" });
          res.end(
            JSON.stringify({
              jsonrpc: "2.0",
              id: null,
              error: { code: -32700, message: `Parse error: ${err.message}` },
            })
          );
        }
      });
      return;
    }

    res.writeHead(404, { "Content-Type": "application/json" });
    res.end(JSON.stringify({ error: "Not found. POST JSON-RPC 2.0 to /mcp or GET /health." }));
  });

  return new Promise((resolve) => {
    server.listen(port, host, () => resolve(server));
  });
}

function startStdioServer(projectRoot) {
  const handle = createMcpHandler(projectRoot);
  const rl = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });
  rl.on("line", (line) => {
    const trimmed = line.trim();
    if (!trimmed) return;
    let resp;
    try {
      resp = handle(JSON.parse(trimmed));
    } catch (err) {
      resp = {
        jsonrpc: "2.0",
        id: null,
        error: { code: -32700, message: `Parse error: ${err.message}` },
      };
    }
    if (resp !== null) {
      process.stdout.write(JSON.stringify(resp) + "\n");
    }
  });
}

// CLI entrypoint when executed directly
const isDirect =
  process.argv[1] && path.resolve(process.argv[1]) === path.resolve(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1"));

if (isDirect) {
  const argv = process.argv.slice(2);
  const flagVal = (name, fallback) => {
    const idx = argv.indexOf(name);
    return idx !== -1 && argv[idx + 1] ? argv[idx + 1] : fallback;
  };
  const projectRoot = flagVal("--path", process.cwd());
  const isHttp = argv.includes("--http");

  if (isHttp) {
    const port = Number(flagVal("--port", "8787"));
    const host = flagVal("--host", "127.0.0.1");
    const token = process.env.PTECHSTACK_MCP_TOKEN || "";
    startHttpServer({ projectRoot, port, host, token }).then(() => {
      process.stderr.write(
        `Ptechstack MCP HTTP server listening on http://${host}:${port}/mcp (root=${path.resolve(projectRoot)})\n`
      );
    });
  } else {
    startStdioServer(projectRoot);
  }
}
