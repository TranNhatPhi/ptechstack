// Ptechstack v1.4.0 Interactive Ecosystem Hub Logic

const INSTALL_COMMANDS = {
  npm: "npx -y ptechstack doctor --fix",
  import: "npx -y ptechstack import ./CLAUDE.md --dry-run",
  action: "uses: TranNhatPhi/ptechstack@v1.4.0  # with: max-always-on: 800, min-score: 80",
  mcp: "npx -y ptechstack mcp --http --port 8787",
  windows:
    "irm https://raw.githubusercontent.com/TranNhatPhi/ptechstack/main/scripts/install.ps1 | iex",
  unix: "curl -fsSL https://raw.githubusercontent.com/TranNhatPhi/ptechstack/main/scripts/install.sh | bash",
};

const ADAPTER_PREVIEWS = {
  claude: `Generated Native Outputs (Claude Code — LocalAgentAdapter):
├── CLAUDE.md                        (~377 tokens Progressive Disclosure index)
└── .claude/
    ├── skills/
    │   ├── codebase-investigation/SKILL.md
    │   ├── architect/SKILL.md
    │   ├── tdd/SKILL.md
    │   ├── code-review/SKILL.md
    │   └── verification/SKILL.md
    ├── agents/
    │   ├── architect.md             (read-only tools: Read, Grep, Glob)
    │   └── reviewer.md              (read-only tools: Read, Grep, Glob)
    └── settings.json                (enforced Bash deny rules from Policy Engine)`,

  gemini: `Generated Native Outputs (Gemini CLI — LocalAgentAdapter):
├── GEMINI.md                        (~377 tokens Progressive Disclosure index)
└── .gemini/
    ├── skills/
    │   ├── codebase-investigation/SKILL.md
    │   ├── architect/SKILL.md
    │   ├── tdd/SKILL.md
    │   ├── code-review/SKILL.md
    │   └── verification/SKILL.md
    ├── agents/
    │   └── reviewer.md              (read-only mode enforced)
    └── settings.json                (contextFileName + skillsDir)`,

  codex: `Generated Native Outputs (OpenAI Codex — LocalAgentAdapter):
├── AGENTS.md                        (~377 tokens Progressive Disclosure index)
├── .agents/
│   └── skills/
│       ├── codebase-investigation/SKILL.md
│       ├── architect/SKILL.md
│       ├── tdd/SKILL.md
│       ├── code-review/SKILL.md
│       └── verification/SKILL.md
└── .codex/
    └── config.toml                  (approval_policy = "on-request")`,

  cursor: `Generated Native Outputs (Cursor — LocalAgentAdapter):
└── .cursor/rules/
    ├── ptechstack-core.mdc          (alwaysApply: true, ~377 tokens lean index)
    ├── codebase-investigation.mdc   (alwaysApply: false — Agent-Requested lazy load)
    ├── code-review.mdc              (alwaysApply: false — read-only review skill)
    └── verification.mdc`,

  copilot: `Generated Native Outputs (GitHub Copilot — LocalAgentAdapter):
└── .github/
    ├── copilot-instructions.md      (~377 tokens lean Progressive Disclosure index)
    └── instructions/
        ├── codebase-investigation.instructions.md
        ├── code-review.instructions.md
        └── verification.instructions.md`,

  windsurf: `Generated Native Outputs (Windsurf — LocalAgentAdapter):
└── .windsurf/rules/
    ├── ptechstack-core.md           (trigger: always_on, ~377 tokens lean index)
    ├── codebase-investigation.md    (trigger: model_decision — lazy loaded)
    ├── code-review.md               (trigger: model_decision — read-only)
    └── verification.md`,

  chatgpt: `Generated Outputs (ChatGPT Web — RemoteAssistantAdapter + Pure-Rust HTTP MCP):
└── .ptechstack/chatgpt/
    ├── PROJECT_INSTRUCTIONS.md      (compact instructions for ChatGPT Projects)
    ├── SKILL_PACK.md                (full portable skills bundle)
    ├── TASK_PACKET_TEMPLATE.md      (structured task handoff contract)
    └── mcp-manifest.json            (8 MCP tools incl. get_handoff_packet)

# Start One-Core native Rust HTTP MCP server:
$ ptechstack mcp --http --port 8787`,

  custom: `Pluggable Declarative Custom Adapter (Zero Rust Core Fork Required):
├── .ptechstack/adapters/cline.yaml  (or bundled inside any community pack!)
└── Run: ptechstack sync --compact
    ├── .clinerules/00-ptechstack-core.md
    └── .clinerules/skills/
        ├── codebase-investigation.md
        ├── architect.md
        ├── tdd.md
        ├── code-review.md
        └── verification.md`,
};

export const ADAPTER_PRESETS = {
  cline: {
    id: "cline",
    name: "Cline / Roo Code",
    root_index_path: ".clinerules/00-ptechstack-core.md",
    skills_dir: ".clinerules/skills",
    skill_file_pattern: "{name}.md",
  },
  aider: {
    id: "aider",
    name: "Aider CLI",
    root_index_path: "CONVENTIONS.md",
    skills_dir: ".aider/skills",
    skill_file_pattern: "{name}.md",
  },
  zed: {
    id: "zed",
    name: "Zed Assistant",
    root_index_path: ".rules",
    skills_dir: ".zed/skills",
    skill_file_pattern: "{name}.md",
  },
  amazonq: {
    id: "amazon-q",
    name: "Amazon Q Developer",
    root_index_path: ".amazonq/rules/ptechstack-core.md",
    skills_dir: ".amazonq/rules/skills",
    skill_file_pattern: "{name}.md",
  },
  continue: {
    id: "continue-dev",
    name: "Continue.dev",
    root_index_path: ".continue/rules/ptechstack-core.md",
    skills_dir: ".continue/rules/skills",
    skill_file_pattern: "{name}.md",
  },
};

const FALLBACK_MARKETPLACE_PACKS = [
  {
    id: "ptechstack-core",
    alias: "core",
    name: "Ptechstack Core Registry",
    author: "TranNhatPhi",
    tier: "official",
    category: "core",
    source: "github:TranNhatPhi/ptechstack",
    subdir: "registry",
    description:
      "5 foundational cross-AI skills (codebase-investigation, architect, tdd, code-review, verification), 5 workflows, and baseline safety policy.",
    skills: ["codebase-investigation", "architect", "tdd", "code-review", "verification"],
    tags: ["core", "tdd", "planning", "review", "verification"],
    license: "MIT",
    verified: true,
  },
  {
    id: "ptechstack-claude-pack",
    alias: "claude",
    name: "Ptechstack + Claude Code Pack",
    author: "TranNhatPhi",
    tier: "official",
    category: "provider-extension",
    source: "github:TranNhatPhi/ptechstack-claude-pack",
    description:
      "Companion pack with subagent read-only review, security audit checklist, and Claude-optimized workflows portable to all 7 adapters.",
    skills: ["claude-subagent-review", "security-audit"],
    tags: ["claude", "security", "subagent", "review"],
    license: "MIT",
    verified: true,
  },
  {
    id: "ptechstack-nextjs-pack",
    alias: "nextjs",
    name: "Next.js App Router & TypeScript Pack",
    author: "TranNhatPhi",
    tier: "official",
    category: "frontend",
    source: "github:TranNhatPhi/ptechstack-nextjs-pack",
    description:
      "App Router architecture, RSC/Client boundaries, TypeScript strictness, and Core Web Vitals & accessibility review skills.",
    skills: ["nextjs-app-router", "frontend-perf-a11y"],
    tags: ["nextjs", "react", "typescript", "frontend", "a11y"],
    license: "MIT",
    verified: true,
  },
  {
    id: "ptechstack-python-ai-pack",
    alias: "python-ai",
    name: "Python AI & LLM Engineering Pack",
    author: "TranNhatPhi",
    tier: "official",
    category: "ai-ml",
    source: "github:TranNhatPhi/ptechstack-python-ai-pack",
    description:
      "Typed Pydantic pipelines, LLM eval harnesses, and cost/latency audit skills for Python AI teams.",
    skills: ["python-llm-pipeline", "llm-eval-cost-review"],
    tags: ["python", "llm", "pydantic", "evals", "ai-ml"],
    license: "MIT",
    verified: true,
  },
  {
    id: "ptechstack-rust-pack",
    alias: "rust",
    name: "Rust Systems & Backend Pack",
    author: "TranNhatPhi",
    tier: "official",
    category: "rust",
    source: "github:TranNhatPhi/ptechstack-rust-pack",
    description:
      "Idiomatic zero-unwrap Rust error handling, async Tokio safety, zero-warning Clippy verification, and unsafe audit skills.",
    skills: ["rust-systems-implementation", "rust-clippy-security-review"],
    tags: ["rust", "tokio", "clippy", "backend", "systems"],
    license: "MIT",
    verified: true,
  },
  {
    id: "ptechstack-pack-template",
    alias: "template",
    name: "Community Pack Starter Template",
    author: "TranNhatPhi",
    tier: "community-template",
    category: "template",
    source: "github:TranNhatPhi/ptechstack-pack-template",
    description:
      "Forkable GitHub Template Repository to author, sign, validate, and publish your own community Ptechstack skill or adapter library.",
    skills: ["pr-summary"],
    tags: ["template", "starter", "community"],
    license: "MIT",
    verified: true,
  },
];

export function computeSavings({ skills, turnsPerDay, devs, pricePerMillion }) {
  // Calibrated to live `ptechstack budget` benchmark:
  // 7 skills -> ~2,939 lazy tokens (~420 tokens/skill) + ~377 compact index (~279 + 14*skills)
  const compactAlwaysOn = Math.round(279 + skills * 14);
  const lazySkillTokens = Math.round(skills * 420);
  const monolithicAlwaysOn = compactAlwaysOn + lazySkillTokens;
  const savedPerTurn = monolithicAlwaysOn - compactAlwaysOn;
  const pctSaved =
    monolithicAlwaysOn === 0 ? 0 : Math.round((savedPerTurn / monolithicAlwaysOn) * 1000) / 10;

  const monthlyTokensSaved = savedPerTurn * turnsPerDay * 22 * devs;
  const yearlyUsdSaved = (monthlyTokensSaved * 12 * pricePerMillion) / 1_000_000;

  return {
    compactAlwaysOn,
    monolithicAlwaysOn,
    pctSaved,
    monthlyTokensSaved,
    yearlyUsdSaved,
  };
}

export function renderCustomAdapterYaml({
  id = "custom-ai",
  name = "Custom AI Tool",
  root_index_path = ".ai-rules/ptechstack-core.md",
  skills_dir = ".ai-rules/skills",
  skill_file_pattern = "{name}.md",
}) {
  const safeId = (id || "custom-ai").trim().toLowerCase().replace(/[^a-z0-9-]/g, "-") || "custom-ai";
  const safeName = (name || "Custom AI Tool").trim();
  const safeRoot = (root_index_path || ".ai-rules/ptechstack-core.md").trim();
  const safeSkills = (skills_dir || ".ai-rules/skills").trim();
  const safePattern = (skill_file_pattern || "{name}.md").trim();

  return `id: ${safeId}
name: ${safeName}
author: community
version: 1.0.0
description: Declarative Progressive Disclosure adapter for ${safeName}
root_index_path: ${safeRoot}
skills_dir: ${safeSkills}
skill_file_pattern: "${safePattern}"
skill_frontmatter: |
  name: {name}
  version: {version}
  mode: {mode}
  description: {description}
`;
}

export function filterMarketplacePacks(packs, { category = "all", query = "" } = {}) {
  const q = (query || "").trim().toLowerCase();
  return (packs || []).filter((p) => {
    if (category && category !== "all" && p.category !== category) return false;
    if (!q) return true;
    const hay = [
      p.id,
      p.alias || "",
      p.name,
      p.author || "",
      p.category || "",
      p.description || "",
      ...(p.skills || []),
      ...(p.tags || []),
    ]
      .join(" ")
      .toLowerCase();
    return hay.includes(q);
  });
}

function formatNumber(n) {
  return n.toLocaleString("en-US");
}

function formatCompactTokens(n) {
  if (n >= 1_000_000_000) return `${(n / 1_000_000_000).toFixed(1)}B`;
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`;
  if (n >= 1_000) return `${(n / 1_000).toFixed(0)}K`;
  return String(n);
}

function copyText(text, btn) {
  if (navigator.clipboard && navigator.clipboard.writeText) {
    navigator.clipboard.writeText(text).then(() => {
      const orig = btn.textContent;
      btn.textContent = "Copied!";
      setTimeout(() => {
        btn.textContent = orig;
      }, 1400);
    });
  }
}

if (typeof document !== "undefined") {
  // 1. Install Tabs
  const installCode = document.getElementById("install-cmd");
  const copyInstallBtn = document.getElementById("copy-install-btn");
  document.querySelectorAll("[data-install]").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll("[data-install]").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      const key = btn.getAttribute("data-install");
      if (installCode && INSTALL_COMMANDS[key]) {
        installCode.textContent = INSTALL_COMMANDS[key];
      }
    });
  });

  if (copyInstallBtn && installCode) {
    copyInstallBtn.addEventListener("click", () =>
      copyText(installCode.textContent || "", copyInstallBtn)
    );
  }

  // 2. Adapter Explorer Tabs
  const adapterPreview = document.getElementById("adapter-preview");
  if (adapterPreview) {
    adapterPreview.textContent = ADAPTER_PREVIEWS.claude;
    document.querySelectorAll("[data-adapter]").forEach((btn) => {
      btn.addEventListener("click", () => {
        document.querySelectorAll("[data-adapter]").forEach((b) => b.classList.remove("active"));
        btn.classList.add("active");
        const key = btn.getAttribute("data-adapter");
        adapterPreview.textContent = ADAPTER_PREVIEWS[key] || "";
      });
    });
  }

  // 3. Token & Dollar Savings Calculator
  const skillsEl = document.getElementById("skills-range");
  const turnsEl = document.getElementById("turns-range");
  const devsEl = document.getElementById("devs-range");
  const modelEl = document.getElementById("model-select");

  function updateCalculator() {
    if (!skillsEl || !turnsEl || !devsEl || !modelEl) return;
    const skills = Number(skillsEl.value);
    const turnsPerDay = Number(turnsEl.value);
    const devs = Number(devsEl.value);
    const pricePerMillion = Number(modelEl.value);

    document.getElementById("skills-val").textContent = `${skills} skills`;
    document.getElementById("turns-val").textContent = `${turnsPerDay} turns`;
    document.getElementById("devs-val").textContent = `${devs} ${devs === 1 ? "dev" : "devs"}`;
    document.getElementById("price-val").textContent = `$${pricePerMillion.toFixed(2)} / 1M tokens`;

    const res = computeSavings({ skills, turnsPerDay, devs, pricePerMillion });

    document.getElementById("mono-tokens").textContent = `~${formatNumber(
      res.monolithicAlwaysOn
    )} tokens/turn`;
    document.getElementById("pt-tokens").textContent = `~${formatNumber(
      res.compactAlwaysOn
    )} tokens/turn`;

    const ptWidth = Math.max(
      4,
      Math.min(100, (res.compactAlwaysOn / res.monolithicAlwaysOn) * 100)
    );
    document.getElementById("pt-bar").style.width = `${ptWidth.toFixed(1)}%`;

    document.getElementById("pct-saved").textContent = `${res.pctSaved.toFixed(1)}%`;
    document.getElementById("monthly-tokens").textContent = formatCompactTokens(
      res.monthlyTokensSaved
    );
    document.getElementById("yearly-usd").textContent = `$${formatNumber(
      Math.round(res.yearlyUsdSaved)
    )}`;
  }

  [skillsEl, turnsEl, devsEl, modelEl].forEach((el) => {
    if (el) el.addEventListener("input", updateCalculator);
  });
  updateCalculator();

  // 4. Interactive Custom Adapter YAML Builder
  const cbId = document.getElementById("cb-id");
  const cbName = document.getElementById("cb-name");
  const cbRoot = document.getElementById("cb-root");
  const cbSkills = document.getElementById("cb-skills");
  const cbPattern = document.getElementById("cb-pattern");
  const cbOut = document.getElementById("cb-yaml-output");
  const cbFile = document.getElementById("cb-filename");
  const cbCopy = document.getElementById("cb-copy-btn");
  const cbDownload = document.getElementById("cb-download-btn");

  function updateAdapterBuilder() {
    if (!cbId || !cbOut) return;
    const yaml = renderCustomAdapterYaml({
      id: cbId.value,
      name: cbName?.value,
      root_index_path: cbRoot?.value,
      skills_dir: cbSkills?.value,
      skill_file_pattern: cbPattern?.value,
    });
    const safeId = (cbId.value || "custom-ai").trim().toLowerCase().replace(/[^a-z0-9-]/g, "-") || "custom-ai";
    cbOut.textContent = yaml;
    if (cbFile) cbFile.textContent = `.ptechstack/adapters/${safeId}.yaml`;
  }

  document.querySelectorAll("[data-preset]").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll("[data-preset]").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      const preset = ADAPTER_PRESETS[btn.getAttribute("data-preset")];
      if (!preset) return;
      if (cbId) cbId.value = preset.id;
      if (cbName) cbName.value = preset.name;
      if (cbRoot) cbRoot.value = preset.root_index_path;
      if (cbSkills) cbSkills.value = preset.skills_dir;
      if (cbPattern) cbPattern.value = preset.skill_file_pattern;
      updateAdapterBuilder();
    });
  });

  [cbId, cbName, cbRoot, cbSkills, cbPattern].forEach((el) => {
    if (el) el.addEventListener("input", updateAdapterBuilder);
  });
  updateAdapterBuilder();

  if (cbCopy && cbOut) {
    cbCopy.addEventListener("click", () => copyText(cbOut.textContent || "", cbCopy));
  }
  if (cbDownload && cbOut && cbId) {
    cbDownload.addEventListener("click", () => {
      const safeId = (cbId.value || "custom-ai").trim().toLowerCase().replace(/[^a-z0-9-]/g, "-") || "custom-ai";
      const blob = new Blob([cbOut.textContent || ""], { type: "text/yaml;charset=utf-8" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `${safeId}.yaml`;
      document.body.appendChild(a);
      a.click();
      a.remove();
      URL.revokeObjectURL(url);
    });
  }

  // 5. Live Searchable Open Community Marketplace (backed by marketplace/index.json)
  const marketGrid = document.getElementById("marketplace-grid");
  const marketSearch = document.getElementById("marketplace-search");
  const marketCount = document.getElementById("marketplace-count");
  let allPacks = FALLBACK_MARKETPLACE_PACKS;
  let activeCategory = "all";

  function renderMarketplace() {
    if (!marketGrid) return;
    const filtered = filterMarketplacePacks(allPacks, {
      category: activeCategory,
      query: marketSearch ? marketSearch.value : "",
    });
    if (marketCount) {
      marketCount.textContent = `${filtered.length} pack${filtered.length === 1 ? "" : "s"}`;
    }
    marketGrid.textContent = "";

    if (filtered.length === 0) {
      const empty = document.createElement("div");
      empty.className = "panel";
      empty.style.gridColumn = "1 / -1";
      empty.textContent =
        "No matching community packs found. Submit yours via Pull Request to marketplace/index.json!";
      marketGrid.appendChild(empty);
      return;
    }

    for (const pack of filtered) {
      const card = document.createElement("div");
      card.className = "pack-card";

      const top = document.createElement("div");
      const header = document.createElement("div");
      header.className = "pack-header";

      const h3 = document.createElement("h3");
      h3.textContent = pack.name;

      const badge = document.createElement("span");
      badge.className = `badge ${pack.verified ? "badge-verified" : "badge-community"}`;
      badge.textContent = pack.verified ? "Verified" : pack.tier || "Community";

      header.append(h3, badge);

      const meta = document.createElement("div");
      meta.className = "pack-meta";
      meta.textContent = `by @${pack.author || "community"} · ${pack.category} · ${pack.license || "MIT"}`;

      const desc = document.createElement("p");
      desc.textContent = pack.description;

      const chips = document.createElement("div");
      chips.className = "skill-chips";
      for (const sk of (pack.skills || []).slice(0, 5)) {
        const chip = document.createElement("span");
        chip.className = "skill-chip";
        chip.textContent = sk;
        chips.appendChild(chip);
      }

      top.append(header, meta, desc, chips);

      const cmdStr = pack.alias
        ? `npx ptechstack add ${pack.alias}`
        : `npx ptechstack install ${pack.source}${pack.subdir ? ` --subdir ${pack.subdir}` : ""}`;

      const cmdRow = document.createElement("div");
      cmdRow.className = "pack-cmd";

      const cmdSpan = document.createElement("span");
      cmdSpan.textContent = cmdStr;

      const copyBtn = document.createElement("button");
      copyBtn.className = "copy-btn";
      copyBtn.type = "button";
      copyBtn.textContent = "Copy";
      copyBtn.addEventListener("click", () => copyText(cmdStr, copyBtn));

      cmdRow.append(cmdSpan, copyBtn);
      card.append(top, cmdRow);
      marketGrid.appendChild(card);
    }
  }

  document.querySelectorAll("#marketplace-filters [data-cat]").forEach((btn) => {
    btn.addEventListener("click", () => {
      document
        .querySelectorAll("#marketplace-filters [data-cat]")
        .forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      activeCategory = btn.getAttribute("data-cat") || "all";
      renderMarketplace();
    });
  });

  if (marketSearch) {
    marketSearch.addEventListener("input", renderMarketplace);
  }

  renderMarketplace();

  // Fetch live marketplace.json generated directly from marketplace/index.json on GitHub Pages
  if (typeof fetch === "function") {
    fetch("./marketplace.json")
      .then((res) => (res.ok ? res.json() : null))
      .then((data) => {
        if (data && Array.isArray(data.packs) && data.packs.length > 0) {
          allPacks = data.packs;
          renderMarketplace();
        }
      })
      .catch(() => {
        // Keep built-in fallback when opened via file://
      });
  }
}
