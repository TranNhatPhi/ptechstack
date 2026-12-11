#!/usr/bin/env node
/**
 * Single-Source Version Synchronizer for Ptechstack Ecosystem.
 * Keeps Cargo.toml (workspace + internal crate deps), package.json, npm-cli,
 * schema packages, VS Code extension, Node MCP server, and Homebrew formula in 100% parity.
 *
 * Usage:
 *   node scripts/sync-version.mjs 1.5.0
 */
import fs from "node:fs";
import path from "node:path";

const ROOT = path.resolve(
  path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1")),
  ".."
);

const newVer = (process.argv[2] || "").replace(/^v/, "").trim();
if (!/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(newVer)) {
  console.error("Usage: node scripts/sync-version.mjs <semver>  (e.g. 1.5.0)");
  process.exit(1);
}

// 1. Cargo.toml (workspace.package version + internal workspace crate dep versions)
const cargoPath = path.join(ROOT, "Cargo.toml");
let cargo = fs.readFileSync(cargoPath, "utf8");
cargo = cargo.replace(/^version = "[^"]+"/m, `version = "${newVer}"`);
cargo = cargo.replace(
  /(ptechstack-[a-z]+ = \{ path = "crates\/ptechstack-[a-z]+", version = ")[^"]+("\s*\})/g,
  `$1${newVer}$2`
);
fs.writeFileSync(cargoPath, cargo, "utf8");

// 2. JSON package manifests
const jsonFiles = [
  "package.json",
  "packages/npm-cli/package.json",
  "packages/skill-schema/package.json",
  "packages/workflow-schema/package.json",
  "extensions/vscode/package.json",
];
for (const rel of jsonFiles) {
  const full = path.join(ROOT, rel);
  const pkg = JSON.parse(fs.readFileSync(full, "utf8"));
  pkg.version = newVer;
  fs.writeFileSync(full, JSON.stringify(pkg, null, 2) + "\n", "utf8");
}

// 3. Node MCP SERVER_VERSION
const mcpPath = path.join(ROOT, "adapters", "chatgpt", "mcp-server", "index.mjs");
let mcp = fs.readFileSync(mcpPath, "utf8");
mcp = mcp.replace(
  /export const SERVER_VERSION = "[^"]+";/,
  `export const SERVER_VERSION = "${newVer}";`
);
fs.writeFileSync(mcpPath, mcp, "utf8");

// 4. Homebrew formula version
const brewPath = path.join(ROOT, "deploy", "homebrew", "ptechstack.rb");
if (fs.existsSync(brewPath)) {
  let brew = fs.readFileSync(brewPath, "utf8");
  brew = brew.replace(/version "[^"]+"/, `version "${newVer}"`);
  fs.writeFileSync(brewPath, brew, "utf8");
}

console.log(`Synchronized Ptechstack workspace version to ${newVer} across 8 manifests.`);
