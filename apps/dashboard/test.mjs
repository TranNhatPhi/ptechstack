import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { startDashboardServer } from "./server.mjs";

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "ptechstack-dash-test-"));

try {
  fs.mkdirSync(path.join(tmp, "registry", "skills", "code-review"), { recursive: true });
  fs.mkdirSync(path.join(tmp, "registry", "workflows"), { recursive: true });
  fs.writeFileSync(
    path.join(tmp, "registry", "skills", "code-review", "SKILL.md"),
    "---\nname: code-review\nversion: 1.0.0\ndescription: Read-only security and correctness review.\nread_only: true\n---\n\n# Objective\nReview code.\n"
  );
  fs.writeFileSync(
    path.join(tmp, "registry", "workflows", "feature-development.yaml"),
    "id: feature-development\nversion: 1.0.0\ntitle: Feature Development\nsteps:\n  - id: review\n    skill: code-review\ncompletion:\n  require:\n    - tests_passed\n    - evidence_recorded\n"
  );
  fs.writeFileSync(path.join(tmp, "CLAUDE.md"), "# Compact Index\n- code-review\n");

  const server = await startDashboardServer({ projectRoot: tmp, port: 0, host: "127.0.0.1" });
  const { port } = server.address();
  const base = `http://127.0.0.1:${port}`;

  try {
    // 1. UI HTML
    const home = await fetch(`${base}/`);
    assert.equal(home.status, 200);
    const html = await home.text();
    assert.ok(html.includes("Task Execution Monitor"));

    // 2. Overview + Skills + Workflows + Budget
    const overview = await (await fetch(`${base}/api/overview`)).json();
    assert.equal(overview.counts.skills, 1);
    assert.equal(overview.counts.workflows, 1);

    const { skills } = await (await fetch(`${base}/api/skills`)).json();
    assert.equal(skills[0].name, "code-review");
    assert.equal(skills[0].read_only, true);

    const { workflows } = await (await fetch(`${base}/api/workflows`)).json();
    assert.equal(workflows[0].gates.length, 2);

    const budget = await (await fetch(`${base}/api/budget`)).json();
    assert.ok(budget.estimated_savings_percent > 50);

    // 3. Create task & Approve plan via REST API
    const createRes = await fetch(`${base}/api/tasks`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        task_id: "TASK-UI-1",
        title: "Add dashboard smoke test",
        objective: "Verify task creation and human approval from dashboard API",
        tier: "standard",
      }),
    });
    assert.equal(createRes.status, 201);

    const approveRes = await fetch(`${base}/api/tasks/TASK-UI-1/approve`, { method: "POST" });
    assert.equal(approveRes.status, 200);
    const approved = await approveRes.json();
    assert.equal(approved.task.plan_approved, true);
    assert.equal(approved.task.state, "IMPLEMENTING");

    // 4. Evaluations & Telemetry APIs (v0.6)
    const evals = await (await fetch(`${base}/api/evaluations`)).json();
    assert.equal(evals.live.max_score, 100);
    assert.equal(evals.live.dimensions.length, 4);

    const tel = await (await fetch(`${base}/api/telemetry`)).json();
    assert.ok(Array.isArray(tel.audits));
    assert.ok(Array.isArray(tel.traces));

    // 5. Skill Marketplace & Remote Workers APIs (v0.9)
    const market = await (await fetch(`${base}/api/marketplace?category=rust`)).json();
    assert.equal(market.count, 1);
    assert.equal(market.packs[0].id, "ptechstack-rust-pack");

    const instRes = await fetch(`${base}/api/marketplace/install`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ id: "ptechstack-rust-pack" }),
    });
    assert.equal(instRes.status, 200);
    const inst = await instRes.json();
    assert.equal(inst.installed, true);

    const workersRes = await (await fetch(`${base}/api/workers`)).json();
    assert.ok(Array.isArray(workersRes.workers));
    assert.ok(Array.isArray(workersRes.jobs));

    console.log("Ptechstack Web Dashboard tests PASSED (UI + all REST APIs + approval + evaluations + marketplace + workers verified).");
  } finally {
    server.close();
  }
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}
