import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import {
  ADAPTER_PRESETS,
  computeSavings,
  filterMarketplacePacks,
  renderCustomAdapterYaml,
} from "./app.js";

const siteDir = path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1"));
const repoRoot = path.resolve(siteDir, "..");
const html = fs.readFileSync(path.join(siteDir, "index.html"), "utf8");
const css = fs.readFileSync(path.join(siteDir, "styles.css"), "utf8");
const marketplace = JSON.parse(
  fs.readFileSync(path.join(repoRoot, "marketplace", "index.json"), "utf8")
);

assert.ok(html.includes('type="module" src="app.js"'), "index.html must load app.js as ES module");
assert.ok(css.includes("--emerald"), "styles.css must define theme tokens");
assert.ok(html.includes("ptechstack.get_handoff_packet"), "MCP table must include 8th handoff tool");

for (const id of [
  "install-cmd",
  "copy-install-btn",
  "skills-range",
  "turns-range",
  "devs-range",
  "model-select",
  "mono-tokens",
  "pt-tokens",
  "pct-saved",
  "monthly-tokens",
  "yearly-usd",
  "adapter-preview",
  "cb-id",
  "cb-yaml-output",
  "cb-copy-btn",
  "cb-download-btn",
  "marketplace-search",
  "marketplace-filters",
  "marketplace-grid",
  "marketplace-count",
]) {
  assert.ok(html.includes(`id="${id}"`), `Missing DOM id="${id}" in site/index.html`);
}

// 1. Verify calculator calibrated to live ptechstack budget benchmark (7 skills -> ~88.6%)
const bench = computeSavings({ skills: 7, turnsPerDay: 80, devs: 5, pricePerMillion: 3.0 });
assert.equal(bench.compactAlwaysOn, 377);
assert.equal(bench.monolithicAlwaysOn, 3317);
assert.ok(bench.pctSaved >= 88.0 && bench.pctSaved <= 89.5);
assert.ok(bench.yearlyUsdSaved > 900);

// 2. Verify live marketplace search & category filter against marketplace/index.json
const rustHits = filterMarketplacePacks(marketplace.packs, { category: "rust", query: "clippy" });
assert.equal(rustHits.length, 1);
assert.equal(rustHits[0].id, "ptechstack-rust-pack");

// 3. Verify Custom Adapter YAML Builder generates valid declarative manifest
const clineYaml = renderCustomAdapterYaml(ADAPTER_PRESETS.cline);
assert.ok(clineYaml.includes("id: cline"));
assert.ok(clineYaml.includes("root_index_path: .clinerules/00-ptechstack-core.md"));
assert.ok(clineYaml.includes('skill_file_pattern: "{name}.md"'));

console.log(
  `Landing page & Ecosystem Hub verification PASSED (7-skill calibration: ${bench.monolithicAlwaysOn} -> ${bench.compactAlwaysOn} tokens, ${bench.pctSaved}% saved, ~$${Math.round(bench.yearlyUsdSaved)}/yr, ${marketplace.packs.length} live packs, ${Object.keys(ADAPTER_PRESETS).length} adapter presets).`
);
