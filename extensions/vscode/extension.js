const fs = require("fs");
const path = require("path");
const { execFile } = require("child_process");
const vscode = require("vscode");

function getWorkspaceRoot() {
  const folders = vscode.workspace.workspaceFolders;
  if (!folders || folders.length === 0) return process.cwd();
  return folders[0].uri.fsPath;
}

function estimateTokens(filePath) {
  try {
    const stat = fs.statSync(filePath);
    return Math.ceil(stat.size / 4);
  } catch {
    return 0;
  }
}

function scanWorkspaceSummary(root) {
  const adapterFiles = [
    "CLAUDE.md",
    "GEMINI.md",
    "AGENTS.md",
    path.join(".ptechstack", "chatgpt", "PROJECT_INSTRUCTIONS.md"),
    path.join(".cursor", "rules", "ptechstack-core.mdc"),
    path.join(".github", "copilot-instructions.md"),
    path.join(".windsurf", "rules", "ptechstack-core.md"),
  ];
  const presentAdapters = adapterFiles.filter((rel) =>
    fs.existsSync(path.join(root, rel))
  );
  const alwaysOnTokens = [
    "CLAUDE.md",
    "GEMINI.md",
    "AGENTS.md",
    path.join(".cursor", "rules", "ptechstack-core.mdc"),
    path.join(".github", "copilot-instructions.md"),
    path.join(".windsurf", "rules", "ptechstack-core.md"),
  ]
    .map((rel) => path.join(root, rel))
    .filter((p) => fs.existsSync(p))
    .map(estimateTokens);
  const avgTokens =
    alwaysOnTokens.length > 0
      ? Math.round(
          alwaysOnTokens.reduce((a, b) => a + b, 0) / alwaysOnTokens.length
        )
      : 0;

  const skills = [];
  const workflows = [];
  for (const regCandidate of [
    path.join(root, ".ptechstack", "registry"),
    path.join(root, "registry"),
  ]) {
    const skillsDir = path.join(regCandidate, "skills");
    if (fs.existsSync(skillsDir)) {
      for (const entry of fs.readdirSync(skillsDir, { withFileTypes: true })) {
        if (entry.isDirectory() && !skills.includes(entry.name)) {
          skills.push(entry.name);
        }
      }
    }
    const wfDir = path.join(regCandidate, "workflows");
    if (fs.existsSync(wfDir)) {
      for (const entry of fs.readdirSync(wfDir)) {
        if (entry.endsWith(".yaml") || entry.endsWith(".yml")) {
          const id = entry.replace(/\.ya?ml$/, "");
          if (!workflows.includes(id)) workflows.push(id);
        }
      }
    }
  }

  const tasks = [];
  const runsDir = path.join(root, ".ptechstack", "runs");
  if (fs.existsSync(runsDir)) {
    for (const file of fs.readdirSync(runsDir)) {
      if (!file.endsWith(".json")) continue;
      try {
        const parsed = JSON.parse(
          fs.readFileSync(path.join(runsDir, file), "utf8")
        );
        if (parsed && parsed.contract && parsed.contract.task_id) {
          tasks.push({
            id: parsed.contract.task_id,
            title: parsed.contract.title || "",
            state: parsed.state || "UNKNOWN",
          });
        }
      } catch {
        // Ignore malformed run file
      }
    }
  }

  return {
    syncedCount: presentAdapters.length,
    totalAdapters: adapterFiles.length,
    avgTokens,
    skills: skills.sort(),
    workflows: workflows.sort(),
    tasks,
  };
}

class PtechstackTreeProvider {
  constructor() {
    this._onDidChangeTreeData = new vscode.EventEmitter();
    this.onDidChangeTreeData = this._onDidChangeTreeData.event;
  }

  refresh() {
    this._onDidChangeTreeData.fire();
  }

  getTreeItem(element) {
    return element;
  }

  getChildren(element) {
    const summary = scanWorkspaceSummary(getWorkspaceRoot());
    if (!element) {
      return [
        new vscode.TreeItem(
          `AI Adapters (${summary.syncedCount}/${summary.totalAdapters} synced, ~${summary.avgTokens} tok/turn)`,
          vscode.TreeItemCollapsibleState.None
        ),
        Object.assign(
          new vscode.TreeItem(
            `Skills (${summary.skills.length})`,
            vscode.TreeItemCollapsibleState.Expanded
          ),
          { section: "skills", items: summary.skills }
        ),
        Object.assign(
          new vscode.TreeItem(
            `Workflows (${summary.workflows.length})`,
            vscode.TreeItemCollapsibleState.Collapsed
          ),
          { section: "workflows", items: summary.workflows }
        ),
        Object.assign(
          new vscode.TreeItem(
            `Tasks (${summary.tasks.length})`,
            vscode.TreeItemCollapsibleState.Collapsed
          ),
          { section: "tasks", items: summary.tasks }
        ),
      ];
    }

    if (element.section === "skills" || element.section === "workflows") {
      return (element.items || []).map(
        (name) =>
          new vscode.TreeItem(name, vscode.TreeItemCollapsibleState.None)
      );
    }

    if (element.section === "tasks") {
      return (element.items || []).map(
        (t) =>
          new vscode.TreeItem(
            `${t.id} [${t.state}] ${t.title}`,
            vscode.TreeItemCollapsibleState.None
          )
      );
    }

    return [];
  }
}

function runCliInOutput(outputChannel, args, onDone) {
  const cfg = vscode.workspace.getConfiguration("ptechstack");
  const bin = cfg.get("binaryPath", "ptechstack");
  const cwd = getWorkspaceRoot();

  outputChannel.show(true);
  outputChannel.appendLine(`> ${bin} ${args.join(" ")}`);
  execFile(bin, args, { cwd }, (err, stdout, stderr) => {
    if (stdout) outputChannel.appendLine(stdout.trim());
    if (stderr) outputChannel.appendLine(stderr.trim());
    if (err) {
      vscode.window.showWarningMessage(
        `Ptechstack CLI error (${bin} ${args[0]}): ${err.message}`
      );
    } else if (onDone) {
      onDone();
    }
  });
}

function activate(context) {
  const outputChannel = vscode.window.createOutputChannel("Ptechstack");
  const treeProvider = new PtechstackTreeProvider();
  vscode.window.registerTreeDataProvider("ptechstack.explorer", treeProvider);

  const statusBar = vscode.window.createStatusBarItem(
    vscode.StatusBarAlignment.Left,
    100
  );
  statusBar.command = "ptechstack.budget";

  const refreshStatus = () => {
    const summary = scanWorkspaceSummary(getWorkspaceRoot());
    statusBar.text = `$(sparkle) Ptechstack: ${summary.syncedCount}/${summary.totalAdapters} AIs | ~${summary.avgTokens} tok`;
    statusBar.tooltip =
      "Click to inspect Ptechstack Token Budget (Progressive Disclosure)";
    statusBar.show();
    treeProvider.refresh();
  };

  refreshStatus();

  const register = (id, handler) =>
    context.subscriptions.push(vscode.commands.registerCommand(id, handler));

  register("ptechstack.doctorFix", () =>
    runCliInOutput(outputChannel, ["doctor", "--fix"], refreshStatus)
  );
  register("ptechstack.syncCompact", () =>
    runCliInOutput(outputChannel, ["sync", "--compact"], refreshStatus)
  );
  register("ptechstack.budget", () =>
    runCliInOutput(outputChannel, ["budget"])
  );
  register("ptechstack.eval", () => runCliInOutput(outputChannel, ["eval"]));
  register("ptechstack.openDashboard", () => {
    const port = vscode.workspace
      .getConfiguration("ptechstack")
      .get("dashboardPort", 4173);
    const term = vscode.window.createTerminal("Ptechstack Dashboard");
    term.show();
    term.sendText(`node apps/dashboard/server.mjs --path . --port ${port}`);
    vscode.env.openExternal(vscode.Uri.parse(`http://127.0.0.1:${port}`));
  });
  register("ptechstack.refresh", refreshStatus);

  context.subscriptions.push(outputChannel, statusBar);
}

function deactivate() {}

module.exports = {
  activate,
  deactivate,
  scanWorkspaceSummary,
  PtechstackTreeProvider,
};
