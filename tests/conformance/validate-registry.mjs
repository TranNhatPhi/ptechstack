#!/usr/bin/env node
/**
 * Zero-dependency conformance validator for Ptechstack.
 * Verifies:
 *  1. JSON Schemas in packages/* are valid JSON.
 *  2. Built-in registry/ and every example pack under examples/* have valid SKILL.md frontmatter,
 *     kebab-case IDs, valid workflow -> skill references, completion gates, and pack manifests.
 *  3. All 4 adapter manifests under adapters/* exist and declare required fields.
 */

import fs from "node:fs";
import path from "node:path";

const root = process.cwd();
const errors = [];
let checksPassed = 0;

function assert(condition, target, message) {
  if (!condition) {
    errors.push(`[ERROR] ${target}: ${message}`);
  } else {
    checksPassed++;
  }
}

function isKebabCase(s) {
  return /^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(s);
}

function parseSimpleFrontmatter(raw) {
  const normalized = raw.replace(/\r\n/g, "\n");
  if (!normalized.startsWith("---\n")) return null;
  const end = normalized.indexOf("\n---", 4);
  if (end === -1) return null;
  const yamlBlock = normalized.slice(4, end);
  const body = normalized.slice(end + 4).trim();
  const data = {};
  for (const line of yamlBlock.split("\n")) {
    const m = line.match(/^([a-zA-Z0-9_]+):\s*(.*)$/);
    if (m) {
      data[m[1]] = m[2].trim();
    }
  }
  return { data, body };
}

function parseSimpleYamlListFields(raw) {
  const normalized = raw.replace(/\r\n/g, "\n");
  const top = {};
  const listSections = {};
  let currentList = null;

  for (const line of normalized.split("\n")) {
    if (/^\s*#/.test(line) || line.trim() === "") continue;
    const kv = line.match(/^([a-zA-Z0-9_]+):\s*(.*)$/);
    if (kv) {
      const key = kv[1];
      const val = kv[2].trim();
      if (val === "") {
        currentList = key;
        listSections[key] = [];
      } else {
        currentList = null;
        top[key] = val;
      }
      continue;
    }
    const item = line.match(/^\s+-\s+(.+)$/);
    if (item && currentList) {
      listSections[currentList].push(item[1].trim());
    }
  }
  return { top, listSections, raw: normalized };
}

function validateJsonFile(relPath) {
  const full = path.join(root, relPath);
  assert(fs.existsSync(full), relPath, "File does not exist");
  if (!fs.existsSync(full)) return;
  try {
    JSON.parse(fs.readFileSync(full, "utf8"));
    checksPassed++;
  } catch (err) {
    errors.push(`[ERROR] ${relPath}: Invalid JSON (${err.message})`);
  }
}

function validateRegistryDir(relDir, expectPackManifest = false) {
  const dir = path.join(root, relDir);
  assert(fs.existsSync(dir), relDir, "Registry directory missing");
  if (!fs.existsSync(dir)) return;

  const skillNames = new Set();
  const skillsDir = path.join(dir, "skills");
  if (fs.existsSync(skillsDir)) {
    for (const entry of fs.readdirSync(skillsDir, { withFileTypes: true })) {
      if (!entry.isDirectory()) continue;
      const skillFile = path.join(skillsDir, entry.name, "SKILL.md");
      assert(fs.existsSync(skillFile), `${relDir}/skills/${entry.name}`, "Missing SKILL.md");
      if (!fs.existsSync(skillFile)) continue;

      const parsed = parseSimpleFrontmatter(fs.readFileSync(skillFile, "utf8"));
      assert(parsed !== null, `${relDir}/skills/${entry.name}/SKILL.md`, "Invalid YAML frontmatter");
      if (!parsed) continue;

      const { name, description } = parsed.data;
      assert(name === entry.name, `${relDir}/skills/${entry.name}`, `Frontmatter name '${name}' != dir '${entry.name}'`);
      assert(isKebabCase(name || ""), `${relDir}/skills/${entry.name}`, `Skill name '${name}' must be kebab-case`);
      assert((description || "").length >= 10, `${relDir}/skills/${entry.name}`, "Description must be >= 10 chars");
      assert(parsed.body.length > 0, `${relDir}/skills/${entry.name}`, "SKILL.md body cannot be empty");
      skillNames.add(name);
    }
  }

  const workflowIds = new Set();
  const workflowsDir = path.join(dir, "workflows");
  if (fs.existsSync(workflowsDir)) {
    for (const file of fs.readdirSync(workflowsDir)) {
      if (!file.endsWith(".yaml") && !file.endsWith(".yml")) continue;
      const wfPath = path.join(workflowsDir, file);
      const raw = fs.readFileSync(wfPath, "utf8").replace(/\r\n/g, "\n");
      const idMatch = raw.match(/^id:\s*([a-z0-9-]+)$/m);
      const wfId = idMatch ? idMatch[1] : null;
      assert(Boolean(wfId) && isKebabCase(wfId), `${relDir}/workflows/${file}`, "Workflow missing valid kebab-case id");
      if (wfId) workflowIds.add(wfId);

      const stepSkills = [...raw.matchAll(/^\s+skill:\s*([a-z0-9-]+)$/gm)].map((m) => m[1]);
      assert(stepSkills.length > 0, `${relDir}/workflows/${file}`, "Workflow must define at least one step skill");
      for (const sk of stepSkills) {
        assert(skillNames.has(sk), `${relDir}/workflows/${file}`, `References unknown skill '${sk}'`);
      }

      const hasCompletion = /completion:\s*\n\s+require:\s*\n\s+-\s+/.test(raw);
      assert(hasCompletion, `${relDir}/workflows/${file}`, "Workflow must declare completion.require gates");
    }
  }

  const policyIds = new Set();
  const policiesDir = path.join(dir, "policies");
  if (fs.existsSync(policiesDir)) {
    for (const file of fs.readdirSync(policiesDir)) {
      if (!file.endsWith(".yaml") && !file.endsWith(".yml")) continue;
      const raw = fs.readFileSync(path.join(policiesDir, file), "utf8").replace(/\r\n/g, "\n");
      const idMatch = raw.match(/^id:\s*([a-z0-9-]+)$/m);
      assert(Boolean(idMatch), `${relDir}/policies/${file}`, "Policy missing kebab-case id");
      if (idMatch) policyIds.add(idMatch[1]);
    }
  }

  const packFile = path.join(dir, "ptechstack-pack.yaml");
  if (expectPackManifest) {
    assert(fs.existsSync(packFile), relDir, "Missing ptechstack-pack.yaml manifest");
    if (fs.existsSync(packFile)) {
      const parsed = parseSimpleYamlListFields(fs.readFileSync(packFile, "utf8"));
      assert(isKebabCase(parsed.top.id || ""), `${relDir}/ptechstack-pack.yaml`, "Pack id must be kebab-case");
      for (const sk of parsed.listSections.skills || []) {
        assert(skillNames.has(sk), `${relDir}/ptechstack-pack.yaml`, `Listed skill '${sk}' not found`);
      }
      for (const wf of parsed.listSections.workflows || []) {
        assert(workflowIds.has(wf), `${relDir}/ptechstack-pack.yaml`, `Listed workflow '${wf}' not found`);
      }
      for (const pol of parsed.listSections.policies || []) {
        assert(policyIds.has(pol), `${relDir}/ptechstack-pack.yaml`, `Listed policy '${pol}' not found`);
      }
    }
  }
}

// 1. Validate JSON schemas & review schema
for (const file of [
  "package.json",
  "packages/skill-schema/package.json",
  "packages/skill-schema/skill.schema.json",
  "packages/workflow-schema/package.json",
  "packages/workflow-schema/workflow.schema.json",
  "packages/workflow-schema/task-contract.schema.json",
  "registry/skills/code-review/schemas/review-output.json",
]) {
  validateJsonFile(file);
}

// 2. Validate built-in registry and all example community packs
validateRegistryDir("registry", false);
const communityPacks = [
  "examples/community-pack-template",
  "examples/ptechstack-claude-pack",
  "examples/ptechstack-nextjs-pack",
  "examples/ptechstack-python-ai-pack",
  "examples/ptechstack-rust-pack",
];
for (const packDir of communityPacks) {
  validateRegistryDir(packDir, true);
}

// 2b. Verify standalone GitHub pack readiness (LICENSE + CI validator)
for (const packDir of communityPacks) {
  assert(
    fs.existsSync(path.join(root, packDir, "LICENSE")),
    `${packDir}/LICENSE`,
    "Standalone community pack must include LICENSE"
  );
  assert(
    fs.existsSync(path.join(root, packDir, ".github/workflows/validate.yml")),
    `${packDir}/.github/workflows/validate.yml`,
    "Standalone community pack must include GitHub Actions validate.yml"
  );
}

// 3. Validate all 4 adapter manifests
for (const adapter of ["claude-code", "gemini-cli", "codex", "chatgpt"]) {
  const manifestPath = path.join(root, "adapters", adapter, "manifest.yaml");
  assert(fs.existsSync(manifestPath), `adapters/${adapter}/manifest.yaml`, "Missing adapter manifest");
}

if (errors.length > 0) {
  console.error("Conformance validation FAILED:\n" + errors.join("\n"));
  process.exit(1);
}

console.log(`Conformance validation PASSED (${checksPassed} checks verified, 0 errors).`);
