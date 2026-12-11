#!/usr/bin/env node
/**
 * Automated validator for marketplace/index.json (Community First PR Gate).
 * Ensures every submitted community pack has valid kebab-case id, author, source URI,
 * no duplicate IDs/aliases, and valid local_example paths when specified.
 */
import fs from "node:fs";
import path from "node:path";

const ROOT = path.resolve(path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1")), "..", "..");
const INDEX_PATH = path.join(ROOT, "marketplace", "index.json");
const CRATE_ASSET_PATH = path.join(ROOT, "crates", "ptechstack-registry", "assets", "marketplace-index.json");

const errors = [];
function assert(cond, msg) {
  if (!cond) errors.push(msg);
}

assert(fs.existsSync(INDEX_PATH), "Missing marketplace/index.json");
const raw = fs.readFileSync(INDEX_PATH, "utf8");
if (fs.existsSync(CRATE_ASSET_PATH)) {
  const crateRaw = fs.readFileSync(CRATE_ASSET_PATH, "utf8").replace(/\r\n/g, "\n").trim();
  const rootRaw = raw.replace(/\r\n/g, "\n").trim();
  assert(
    crateRaw === rootRaw,
    "crates/ptechstack-registry/assets/marketplace-index.json is out of sync with marketplace/index.json"
  );
} else {
  errors.push("Missing crates/ptechstack-registry/assets/marketplace-index.json (needed for crates.io packaging)");
}
const data = JSON.parse(raw);

assert(typeof data.schema_version === "string" && /^\d+\.\d+\.\d+$/.test(data.schema_version), "Invalid schema_version");
assert(Array.isArray(data.packs) && data.packs.length >= 1, "packs must be a non-empty array");

const seenIds = new Set();
const seenAliases = new Set();
const allowedTiers = new Set(["official", "community", "community-template", "verified-partner"]);

for (const pack of data.packs || []) {
  assert(typeof pack.id === "string" && /^[a-z0-9]+(-[a-z0-9]+)*$/.test(pack.id), `Invalid pack id: ${pack.id}`);
  assert(!seenIds.has(pack.id), `Duplicate pack id: ${pack.id}`);
  seenIds.add(pack.id);

  if (pack.alias) {
    assert(!seenAliases.has(pack.alias), `Duplicate pack alias: ${pack.alias}`);
    seenAliases.add(pack.alias);
  }
  assert(typeof pack.name === "string" && pack.name.length >= 3, `Invalid name for ${pack.id}`);
  if (pack.version !== undefined) {
    assert(
      typeof pack.version === "string" && /^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(pack.version),
      `Invalid SemVer version '${pack.version}' for ${pack.id}`
    );
  }
  if (pack.publisher_public_key !== undefined && pack.publisher_public_key !== null) {
    assert(
      typeof pack.publisher_public_key === "string" && /^[a-fA-F0-9]{64}$/.test(pack.publisher_public_key),
      `Invalid Ed25519 publisher_public_key hex for ${pack.id}`
    );
  }
  if (pack.dependencies !== undefined) {
    assert(Array.isArray(pack.dependencies), `dependencies must be an array for ${pack.id}`);
  }
  assert(typeof pack.author === "string" && pack.author.trim().length > 0, `Missing author for ${pack.id}`);
  assert(allowedTiers.has(pack.tier), `Invalid tier '${pack.tier}' for ${pack.id}`);
  assert(typeof pack.source === "string" && /^(github:|https:\/\/|path:).+/.test(pack.source), `Invalid source '${pack.source}' for ${pack.id}`);
  assert(typeof pack.description === "string" && pack.description.length >= 10, `Short/missing description for ${pack.id}`);
  assert(Array.isArray(pack.skills), `skills must be array for ${pack.id}`);
  assert(typeof pack.license === "string" && pack.license.length >= 2, `Missing license for ${pack.id}`);

  if (pack.local_example) {
    const absExample = path.join(ROOT, pack.local_example);
    assert(fs.existsSync(absExample), `local_example path does not exist for ${pack.id}: ${pack.local_example}`);
  }
}

if (errors.length > 0) {
  console.error("Marketplace Index validation FAILED:\n" + errors.map((e) => `  - ${e}`).join("\n"));
  process.exit(1);
}

console.log(`Marketplace Index validation PASSED (${data.packs.length} packs verified, schema v${data.schema_version}).`);
