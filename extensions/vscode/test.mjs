import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import Module from "node:module";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(__dirname, "..", "..");

// 1. Validate VS Code extension manifest
const pkg = JSON.parse(
  fs.readFileSync(path.join(__dirname, "package.json"), "utf8")
);
assert.equal(pkg.name, "ptechstack-vscode");
assert.equal(pkg.main, "./extension.js");
assert.equal(pkg.contributes.commands.length, 6);

// 2. Mock the `vscode` API cleanly to test activate() & TreeDataProvider
const registeredCommands = new Map();
let registeredProvider = null;
let statusBarText = "";

const mockVscode = {
  workspace: {
    workspaceFolders: [{ uri: { fsPath: repoRoot } }],
    getConfiguration: () => ({
      get: (_k, def) => def,
    }),
  },
  window: {
    createOutputChannel: () => ({
      show() {},
      appendLine() {},
      dispose() {},
    }),
    registerTreeDataProvider: (_id, provider) => {
      registeredProvider = provider;
    },
    createStatusBarItem: () => ({
      set text(v) {
        statusBarText = v;
      },
      get text() {
        return statusBarText;
      },
      show() {},
      dispose() {},
    }),
    showWarningMessage() {},
    createTerminal: () => ({ show() {}, sendText() {} }),
  },
  commands: {
    registerCommand: (id, fn) => {
      registeredCommands.set(id, fn);
      return { dispose() {} };
    },
  },
  env: { openExternal() {} },
  Uri: { parse: (u) => u },
  StatusBarAlignment: { Left: 1 },
  TreeItemCollapsibleState: { None: 0, Collapsed: 1, Expanded: 2 },
  TreeItem: class {
    constructor(label, collapsibleState) {
      this.label = label;
      this.collapsibleState = collapsibleState;
    }
  },
  EventEmitter: class {
    constructor() {
      this.event = () => {};
    }
    fire() {}
  },
};

const origLoad = Module._load;
Module._load = function (request, parent, isMain) {
  if (request === "vscode") return mockVscode;
  return origLoad.call(this, request, parent, isMain);
};

const ext = origLoad(path.join(__dirname, "extension.js"), null, false);
const ctx = { subscriptions: [] };
ext.activate(ctx);

assert.equal(registeredCommands.size, 6, "All 6 VS Code commands must register");
assert.ok(registeredProvider, "TreeDataProvider must be registered");
assert.ok(
  statusBarText.includes("Ptechstack:"),
  "Status bar must display Ptechstack token summary"
);

const rootNodes = registeredProvider.getChildren();
assert.equal(rootNodes.length, 4);
const skillsNode = rootNodes.find((n) => n.section === "skills");
assert.ok(
  skillsNode.items.length >= 5,
  "Sidebar must discover built-in skills from workspace registry"
);

const skillChildren = registeredProvider.getChildren(skillsNode);
assert.ok(skillChildren.some((c) => c.label === "code-review"));

console.log(
  `VS Code Extension tests PASSED (${registeredCommands.size} commands, ${skillsNode.items.length} skills discovered, status='${statusBarText}').`
);
