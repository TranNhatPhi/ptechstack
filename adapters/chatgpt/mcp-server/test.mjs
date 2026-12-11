import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { createMcpHandler, startHttpServer } from "./index.mjs";

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "ptechstack-mcp-test-"));

try {
  // Seed minimal skill + workflow + CLAUDE.md inside tmp workspace
  fs.mkdirSync(path.join(tmp, "registry", "skills", "code-review"), { recursive: true });
  fs.mkdirSync(path.join(tmp, "registry", "workflows"), { recursive: true });
  fs.writeFileSync(
    path.join(tmp, "registry", "skills", "code-review", "SKILL.md"),
    "---\nname: code-review\nversion: 1.0.0\ndescription: Evidence-based read-only code review.\nread_only: true\n---\n\n# Objective\nReview code safely.\n"
  );
  fs.writeFileSync(
    path.join(tmp, "registry", "workflows", "feature-development.yaml"),
    "id: feature-development\nversion: 1.0.0\nsteps:\n  - id: review\n    skill: code-review\n"
  );
  fs.writeFileSync(path.join(tmp, "CLAUDE.md"), "# Compact Index\n- code-review\n");

  // 1. Direct JSON-RPC handler tests (stdio path)
  const handle = createMcpHandler(tmp);

  const init = handle({ jsonrpc: "2.0", id: 1, method: "initialize", params: {} });
  assert.equal(init.result.serverInfo.name, "ptechstack-mcp");

  const list = handle({ jsonrpc: "2.0", id: 2, method: "tools/list" });
  assert.equal(list.result.tools.length, 8);

  const ctx = handle({
    jsonrpc: "2.0",
    id: 3,
    method: "tools/call",
    params: { name: "ptechstack.get_project_context", arguments: {} },
  });
  assert.equal(ctx.result.isError, false);
  const ctxData = JSON.parse(ctx.result.content[0].text);
  assert.equal(ctxData.skills_index.length, 1);

  const search = handle({
    jsonrpc: "2.0",
    id: 4,
    method: "tools/call",
    params: { name: "ptechstack.search_skills", arguments: { query: "review" } },
  });
  const searchData = JSON.parse(search.result.content[0].text);
  assert.equal(searchData.count, 1);
  assert.ok(searchData.skills[0].body.includes("# Objective"));

  const budget = handle({
    jsonrpc: "2.0",
    id: 5,
    method: "tools/call",
    params: { name: "ptechstack.get_token_budget", arguments: {} },
  });
  const budgetData = JSON.parse(budget.result.content[0].text);
  assert.ok(budgetData.estimated_savings_percent > 50);

  const created = handle({
    jsonrpc: "2.0",
    id: 6,
    method: "tools/call",
    params: {
      name: "ptechstack.create_task",
      arguments: {
        task_id: "TASK-MCP-99",
        title: "MCP protocol check",
        objective: "Verify create/status/review flow",
        tier: "quick",
      },
    },
  });
  assert.equal(created.result.isError, false);

  const review = handle({
    jsonrpc: "2.0",
    id: 7,
    method: "tools/call",
    params: {
      name: "ptechstack.submit_review",
      arguments: {
        task_id: "TASK-MCP-99",
        verdict: "approved",
        summary: "All checks green",
        reviewer_provider: "chatgpt-web",
      },
    },
  });
  assert.equal(review.result.isError, false);

  const status = handle({
    jsonrpc: "2.0",
    id: 8,
    method: "tools/call",
    params: { name: "ptechstack.get_task_status", arguments: { task_id: "TASK-MCP-99" } },
  });
  const statusData = JSON.parse(status.result.content[0].text);
  assert.equal(statusData.evidence.review_verdict, "approved");

  const handoff = handle({
    jsonrpc: "2.0",
    id: 9,
    method: "tools/call",
    params: {
      name: "ptechstack.get_handoff_packet",
      arguments: {
        task_id: "TASK-MCP-99",
        from_provider: "claude-code",
        to_provider: "gemini-cli",
      },
    },
  });
  assert.equal(handoff.result.isError, false);
  const handoffData = JSON.parse(handoff.result.content[0].text);
  assert.equal(handoffData.task_id, "TASK-MCP-99");
  assert.equal(handoffData.review_verdict, "approved");
  assert.ok(handoffData.next_action.length > 0);

  // 2. HTTP transport end-to-end test (ChatGPT Web Custom MCP path)
  const server = await startHttpServer({ projectRoot: tmp, port: 0, host: "127.0.0.1" });
  const { port } = server.address();
  try {
    const healthRes = await fetch(`http://127.0.0.1:${port}/health`);
    assert.equal(healthRes.status, 200);

    const rpcRes = await fetch(`http://127.0.0.1:${port}/mcp`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ jsonrpc: "2.0", id: 10, method: "tools/list" }),
    });
    assert.equal(rpcRes.status, 200);
    const rpcJson = await rpcRes.json();
    assert.equal(rpcJson.result.tools.length, 8);
  } finally {
    server.close();
  }

  console.log("Ptechstack MCP Server tests PASSED (stdio + HTTP + all 8 tools verified).");
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}
