// Ptechstack Interactive Landing Page Logic

const INSTALL_COMMANDS = {
  npm: "npm install -g ptechstack",
  windows:
    "irm https://raw.githubusercontent.com/TranNhatPhi/ptechstack/main/scripts/install.ps1 | iex",
  unix: "curl -fsSL https://raw.githubusercontent.com/TranNhatPhi/ptechstack/main/scripts/install.sh | bash",
  mcp: "claude mcp add ptechstack -- npx -y ptechstack mcp",
  quickstart:
    "npx ptechstack init && npx ptechstack add core && npx ptechstack sync --compact && npx ptechstack budget",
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

  chatgpt: `Generated Outputs (ChatGPT Web — RemoteAssistantAdapter + HTTP MCP):
└── .ptechstack/chatgpt/
    ├── PROJECT_INSTRUCTIONS.md      (compact instructions for ChatGPT Projects)
    ├── SKILL_PACK.md                (full portable skills bundle)
    ├── TASK_PACKET_TEMPLATE.md      (structured task handoff contract)
    └── mcp-manifest.json            (7 MCP tools manifest)

# Start HTTP MCP bridge for ChatGPT Web custom connectors:
$ PTECHSTACK_MCP_TOKEN="secret" node adapters/chatgpt/mcp-server/index.mjs --http --port 8787`,

  cursor: `Generated Native Outputs (Cursor — LocalAgentAdapter):
└── .cursor/rules/
    ├── ptechstack-core.mdc          (alwaysApply: true, ~377 tokens lean index)
    ├── feature-planning.mdc         (alwaysApply: false — Agent-Requested lazy load)
    ├── code-review.mdc              (alwaysApply: false — read-only review skill)
    └── verification-before-completion.mdc`,

  copilot: `Generated Native Outputs (GitHub Copilot — LocalAgentAdapter):
└── .github/
    ├── copilot-instructions.md      (~377 tokens lean Progressive Disclosure index)
    └── instructions/
        ├── feature-planning.instructions.md
        ├── code-review.instructions.md
        └── verification-before-completion.instructions.md`,

  windsurf: `Generated Native Outputs (Windsurf — LocalAgentAdapter):
└── .windsurf/rules/
    ├── ptechstack-core.md           (trigger: always_on, ~377 tokens lean index)
    ├── feature-planning.md          (trigger: model_decision — lazy loaded)
    ├── code-review.md               (trigger: model_decision — read-only)
    └── verification-before-completion.md`,
};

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

  // 2. Pack copy buttons
  document.querySelectorAll("[data-copy]").forEach((btn) => {
    btn.addEventListener("click", () => {
      copyText(btn.getAttribute("data-copy") || "", btn);
    });
  });

  // 3. Adapter Explorer Tabs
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

  // 4. Token & Dollar Savings Calculator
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

    const ptWidth = Math.max(4, Math.min(100, (res.compactAlwaysOn / res.monolithicAlwaysOn) * 100));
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
}
