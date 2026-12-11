#!/usr/bin/env node
/**
 * Validates all 9 Universal Contract JSON Schemas across the Ptechstack ecosystem,
 * checks version parity across workspace manifests, and validates example custom adapters.
 */
import fs from "node:fs";
import path from "node:path";

const ROOT = path.resolve(
  path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1")),
  "..",
  ".."
);

const REQUIRED_SCHEMAS = [
  "packages/skill-schema/skill.schema.json",
  "packages/workflow-schema/workflow.schema.json",
  "packages/workflow-schema/task-contract.schema.json",
  "marketplace/index.schema.json",
  "schemas/adapter-manifest.schema.json",
  "schemas/pack-manifest.schema.json",
  "schemas/policy.schema.json",
  "schemas/evaluation.schema.json",
  "schemas/handoff-packet.schema.json",
];

const errors = [];
function assert(cond, msg) {
  if (!cond) errors.push(msg);
}

for (const rel of REQUIRED_SCHEMAS) {
  const abs = path.join(ROOT, rel);
  if (!fs.existsSync(abs)) {
    errors.push(`Missing Universal Contract schema: ${rel}`);
    continue;
  }
  try {
    const parsed = JSON.parse(fs.readFileSync(abs, "utf8"));
    assert(typeof parsed.$schema === "string", `${rel}: missing $schema`);
    assert(typeof parsed.title === "string", `${rel}: missing title`);
    assert(parsed.type === "object", `${rel}: root type must be object`);
  } catch (e) {
    errors.push(`Invalid JSON in ${rel}: ${e.message}`);
  }
}

// Validate example declarative custom adapters for safety (no path traversal) & required fields
const customDir = path.join(ROOT, "examples", "custom-adapters");
assert(fs.existsSync(customDir), "Missing examples/custom-adapters directory");
let customCount = 0;
if (fs.existsSync(customDir)) {
  for (const file of fs.readdirSync(customDir)) {
    if (!file.endsWith(".yaml") && !file.endsWith(".yml")) continue;
    customCount++;
    const raw = fs.readFileSync(path.join(customDir, file), "utf8");
    for (const key of ["id:", "name:", "root_index_path:", "skills_dir:"]) {
      assert(raw.includes(key), `examples/custom-adapters/${file}: missing required field '${key}'`);
    }
    assert(!raw.includes(".."), `examples/custom-adapters/${file}: forbidden '..' path traversal`);
  }
}
assert(customCount >= 2, "Expected at least 2 example custom adapters");

// Validate single-source version parity across Cargo.toml and JS/TS packages
const cargoToml = fs.readFileSync(path.join(ROOT, "Cargo.toml"), "utf8");
const cargoVerMatch = cargoToml.match(/^version\s*=\s*"([^"]+)"/m);
assert(Boolean(cargoVerMatch), "Could not read workspace version from Cargo.toml");
const workspaceVersion = cargoVerMatch ? cargoVerMatch[1] : "";

for (const pkgRel of [
  "package.json",
  "packages/npm-cli/package.json",
  "packages/skill-schema/package.json",
  "packages/workflow-schema/package.json",
  "extensions/vscode/package.json",
]) {
  const pkg = JSON.parse(fs.readFileSync(path.join(ROOT, pkgRel), "utf8"));
  assert(
    pkg.version === workspaceVersion,
    `Version mismatch in ${pkgRel}: expected ${workspaceVersion} (Cargo.toml), got ${pkg.version}`
  );
}

if (errors.length > 0) {
  console.error("Universal Contracts & Version Parity validation FAILED:\n" + errors.map((e) => `  - ${e}`).join("\n"));
  process.exit(1);
}

console.log(
  `Universal Contracts validation PASSED (${REQUIRED_SCHEMAS.length} schemas, ${customCount} custom adapters, version ${workspaceVersion} synced across 6 manifests).`
);
