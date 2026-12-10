const TITLES = {
  overview: ["Workspace Overview", "Live Ptechstack telemetry across Claude Code, Gemini CLI, Codex, and ChatGPT Web"],
  tasks: ["Task Execution Monitor", "Create Task Contracts, enforce human approval gates, and inspect verification evidence"],
  skills: ["Skill Registry", "One source of truth — click any skill to inspect its lazy-loaded SKILL.md body"],
  workflows: ["Workflow Explorer", "Multi-step engineering pipelines with mandatory completion gates"],
  budget: ["Token Budget & Analytics", "Live measurement of Progressive Disclosure savings vs. monolithic prompt files"],
  evaluations: ["Evaluations & Traces", "4-dimension benchmark scorecard, RBAC governance audit log, and OTel spans"],
  marketplace: ["Skill Marketplace & Remote Workers", "Install verified community skill packs in 1 click and monitor remote ptechstack-worker jobs"],
};

let cachedSkills = [];

function esc(s) {
  return String(s ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
}

async function fetchJson(url, opts) {
  const res = await fetch(url, opts);
  const data = await res.json();
  if (!res.ok) throw new Error(data.error || `HTTP ${res.status}`);
  return data;
}

async function loadOverview() {
  const data = await fetchJson("/api/overview");
  document.getElementById("workspace-name").textContent = data.project_name;
  document.getElementById("kpi-savings").textContent = `${data.budget.estimated_savings_percent.toFixed(1)}%`;
  document.getElementById("kpi-skills").textContent = data.counts.skills;
  document.getElementById("kpi-tasks").textContent = data.counts.tasks;
  document.getElementById("kpi-approval").textContent = data.counts.waiting_approval;

  document.getElementById("adapters-tbody").innerHTML = data.adapters
    .map(
      (a) => `<tr>
        <td><strong>${esc(a.name)}</strong><br/><code>${esc(a.rules_file)}</code></td>
        <td>${esc(a.category)}</td>
        <td><span class="badge ${a.synced ? "b-green" : "b-muted"}">${a.synced ? "Synced" : "Run sync"}</span></td>
      </tr>`
    )
    .join("");

  document.getElementById("routing-tbody").innerHTML = data.routing
    .map(
      (r) => `<tr>
        <td><strong>${esc(r.role)}</strong></td>
        <td>${esc(r.primary)}</td>
        <td>${esc(r.secondary)}</td>
        <td><span class="badge b-cyan">${esc(r.mode)}</span></td>
      </tr>`
    )
    .join("");
}

async function loadTasks() {
  const { tasks } = await fetchJson("/api/tasks");
  const tbody = document.getElementById("tasks-tbody");
  if (!tasks.length) {
    tbody.innerHTML = `<tr><td colspan="6" style="color:var(--muted);">No tasks yet. Create your first Task Contract above or run <code>ptechstack task create</code>.</td></tr>`;
    return;
  }
  tbody.innerHTML = tasks
    .map((t) => {
      const id = t.contract.task_id;
      const ev = t.evidence
        ? `<span class="badge ${t.evidence.tests_passed ? "b-green" : "b-amber"}">tests=${t.evidence.tests_passed} · review=${esc(t.evidence.review_verdict || "pending")}</span>`
        : `<span class="badge b-muted">None</span>`;
      const actionBtn = t.plan_approved
        ? `<span class="badge b-green">Approved</span>`
        : `<button class="btn btn-sm btn-emerald" data-approve="${esc(id)}" type="button">Approve Plan</button>`;
      return `<tr>
        <td><code>${esc(id)}</code></td>
        <td><strong>${esc(t.contract.title)}</strong><br/><span style="color:var(--muted); font-size:0.78rem;">${esc(t.contract.workflow_id || "feature-development")}</span></td>
        <td><span class="badge b-cyan">${esc(t.state)}</span></td>
        <td>${t.plan_approved ? "✓ Yes" : "Pending"}</td>
        <td>${ev}</td>
        <td>${actionBtn}</td>
      </tr>`;
    })
    .join("");

  tbody.querySelectorAll("[data-approve]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const id = btn.getAttribute("data-approve");
      await fetchJson(`/api/tasks/${encodeURIComponent(id)}/approve`, { method: "POST" });
      await refreshAll();
    });
  });
}

function renderSkills() {
  const q = (document.getElementById("skill-search").value || "").toLowerCase();
  const mode = document.getElementById("skill-mode-filter").value;
  const filtered = cachedSkills.filter((s) => {
    if (mode === "ro" && !s.read_only) return false;
    if (mode === "rw" && s.read_only) return false;
    return !q || s.name.toLowerCase().includes(q) || s.description.toLowerCase().includes(q);
  });
  const grid = document.getElementById("skills-grid");
  grid.innerHTML = filtered
    .map(
      (s) => `<div class="skill-card" data-skill="${esc(s.name)}">
        <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:6px;">
          <h3><code>${esc(s.name)}</code></h3>
          <span class="badge ${s.read_only ? "b-cyan" : "b-amber"}">${s.read_only ? "RO" : "RW"}</span>
        </div>
        <p>${esc(s.description)}</p>
        <div style="font-size:0.74rem; color:var(--muted);">v${esc(s.version)} · ~${s.estimated_tokens} lazy tokens</div>
      </div>`
    )
    .join("");

  const viewer = document.getElementById("skill-viewer");
  grid.querySelectorAll("[data-skill]").forEach((card) => {
    card.addEventListener("click", () => {
      const name = card.getAttribute("data-skill");
      const found = cachedSkills.find((s) => s.name === name);
      if (found) {
        viewer.style.display = "block";
        viewer.textContent = `# Skill: ${found.name} (v${found.version}, read_only=${found.read_only})\n\n${found.body}`;
      }
    });
  });
}

async function loadSkills() {
  const { skills } = await fetchJson("/api/skills");
  cachedSkills = skills;
  renderSkills();
}

async function loadWorkflows() {
  const { workflows } = await fetchJson("/api/workflows");
  document.getElementById("workflows-list").innerHTML = workflows
    .map(
      (w) => `<div class="card">
        <div style="display:flex; justify-content:space-between; align-items:center;">
          <h2>${esc(w.title)} <code>(${esc(w.id)} v${esc(w.version)})</code></h2>
        </div>
        <p style="color:var(--muted); font-size:0.86rem;">${esc(w.description)}</p>
        <div class="step-chain">
          ${w.steps.map((st) => `<span class="step-pill">${esc(st)}</span>`).join("<span>→</span>")}
        </div>
        <div style="margin-top:8px; font-size:0.8rem; color:var(--muted);">
          Required gates: ${w.gates.map((g) => `<span class="badge b-green">${esc(g)}</span>`).join(" ")}
        </div>
      </div>`
    )
    .join("");
}

async function loadBudget() {
  const b = await fetchJson("/api/budget");
  document.getElementById("b-mono").textContent = `~${b.monolithic_baseline_tokens.toLocaleString()} tokens/turn`;
  document.getElementById("b-compact").textContent = `~${b.average_always_on_tokens.toLocaleString()} tokens/turn (${b.estimated_savings_percent.toFixed(1)}% saved)`;
  const pct = b.monolithic_baseline_tokens
    ? Math.max(4, Math.min(100, (b.average_always_on_tokens / b.monolithic_baseline_tokens) * 100))
    : 12;
  document.getElementById("b-compact-bar").style.width = `${pct.toFixed(1)}%`;

  document.getElementById("budget-assets-tbody").innerHTML = b.lazy_assets
    .map(
      (a) => `<tr>
        <td><code>${esc(a.path)}</code></td>
        <td>${a.bytes.toLocaleString()}</td>
        <td>~${a.estimated_tokens.toLocaleString()}</td>
      </tr>`
    )
    .join("");
}

async function loadEvaluations() {
  const { live } = await fetchJson("/api/evaluations");
  document.getElementById("eval-grade").textContent = `Grade ${live.grade}`;
  document.getElementById("eval-score").textContent = `${live.total_score} / ${live.max_score}`;
  document.getElementById("eval-dims-tbody").innerHTML = live.dimensions
    .map(
      (d) => `<tr>
        <td><code>${esc(d.name)}</code></td>
        <td><strong>${d.score}/${d.max_score}</strong></td>
        <td style="color:var(--muted);">${esc(d.summary)}</td>
      </tr>`
    )
    .join("");

  const tel = await fetchJson("/api/telemetry");
  const tbody = document.getElementById("telemetry-audits-tbody");
  if (!tel.audits.length) {
    tbody.innerHTML = `<tr><td colspan="3" style="color:var(--muted);">No audit events recorded yet. Run <code>ptechstack eval</code> or <code>ptechstack rbac</code>.</td></tr>`;
  } else {
    tbody.innerHTML = tel.audits
      .map(
        (a) => `<tr>
          <td><code>${esc(a.action)}</code> (${esc(a.target)})</td>
          <td>${esc(a.actor)} / ${esc(a.role)}</td>
          <td><span class="badge ${a.outcome === "denied" ? "b-amber" : "b-green"}">${esc(a.outcome)}</span></td>
        </tr>`
      )
      .join("");
  }
}

async function loadMarketplace() {
  const cat = document.getElementById("market-category")?.value || "all";
  const q = document.getElementById("market-search")?.value || "";
  const { packs } = await fetchJson(
    `/api/marketplace?category=${encodeURIComponent(cat)}&q=${encodeURIComponent(q)}`
  );
  const grid = document.getElementById("marketplace-grid");
  grid.innerHTML = packs
    .map(
      (p) => `<div class="skill-card">
        <div style="display:flex; justify-content:space-between; align-items:center; gap:8px;">
          <strong>${esc(p.name)}</strong>
          <span class="badge ${p.installed ? "b-green" : "b-blue"}">${p.installed ? "Installed" : esc(p.category)}</span>
        </div>
        <p style="font-size:0.84rem; color:var(--muted); margin:8px 0;">${esc(p.description)}</p>
        <div style="font-size:0.78rem; margin-bottom:10px;">
          <code>${esc(p.install_cmd)}</code>
        </div>
        <button class="btn ${p.installed ? "btn-ghost" : ""}" data-install-pack="${esc(p.id)}" type="button">
          ${p.installed ? "Re-install Pack" : "+ 1-Click Install"}
        </button>
      </div>`
    )
    .join("");

  grid.querySelectorAll("[data-install-pack]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const id = btn.getAttribute("data-install-pack");
      await fetchJson("/api/marketplace/install", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ id }),
      });
      await refreshAll();
    });
  });

  const { workers, jobs } = await fetchJson("/api/workers");
  const tbody = document.getElementById("workers-tbody");
  if (!jobs.length && !workers.length) {
    tbody.innerHTML = `<tr><td colspan="4" style="color:var(--muted);">No remote workers registered yet. Run <code>ptechstack-worker</code> against <code>ptechstack-api</code>.</td></tr>`;
  } else {
    const rows = jobs.map(
      (j) => `<tr>
        <td><code>${esc(j.job_id)}</code> (${esc(j.assigned_worker || "unassigned")})</td>
        <td><code>${esc(j.task_id)}</code></td>
        <td><span class="badge ${j.status === "succeeded" ? "b-green" : "b-amber"}">${esc(j.status)}</span></td>
        <td style="color:var(--muted);">${esc(j.summary || j.commands?.join(", ") || "")}</td>
      </tr>`
    );
    tbody.innerHTML = rows.length
      ? rows.join("")
      : workers
          .map(
            (w) => `<tr>
              <td><code>${esc(w.worker_id)}</code> (${esc(w.hostname)})</td>
              <td>-</td>
              <td><span class="badge b-green">${esc(w.status)}</span></td>
              <td style="color:var(--muted);">${esc((w.capabilities || []).join(", "))}</td>
            </tr>`
          )
          .join("");
  }
}

async function refreshAll() {
  await Promise.all([
    loadOverview(),
    loadTasks(),
    loadSkills(),
    loadWorkflows(),
    loadBudget(),
    loadEvaluations(),
    loadMarketplace(),
  ]);
}

// Navigation
document.querySelectorAll("[data-view]").forEach((btn) => {
  btn.addEventListener("click", () => {
    const view = btn.getAttribute("data-view");
    document.querySelectorAll("[data-view]").forEach((b) => b.classList.remove("active"));
    btn.classList.add("active");
    document.querySelectorAll(".view").forEach((v) => v.classList.remove("active"));
    document.getElementById(`view-${view}`).classList.add("active");
    const [t, sub] = TITLES[view];
    document.getElementById("page-title").textContent = t;
    document.getElementById("page-sub").textContent = sub;
  });
});

document.getElementById("refresh-btn").addEventListener("click", refreshAll);
document.getElementById("skill-search").addEventListener("input", renderSkills);
document.getElementById("skill-mode-filter").addEventListener("change", renderSkills);
document.getElementById("market-search").addEventListener("input", loadMarketplace);
document.getElementById("market-category").addEventListener("change", loadMarketplace);

document.getElementById("create-task-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  const payload = {
    task_id: document.getElementById("f-task-id").value,
    title: document.getElementById("f-title").value,
    objective: document.getElementById("f-objective").value,
    tier: document.getElementById("f-tier").value,
  };
  await fetchJson("/api/tasks", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(payload),
  });
  e.target.reset();
  await refreshAll();
});

refreshAll();
