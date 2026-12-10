import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { computeSavings } from "./app.js";

const siteDir = path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1"));
const html = fs.readFileSync(path.join(siteDir, "index.html"), "utf8");
const css = fs.readFileSync(path.join(siteDir, "styles.css"), "utf8");

assert.ok(html.includes('type="module" src="app.js"'), "index.html must load app.js as ES module");
assert.ok(css.includes("--emerald"), "styles.css must define theme tokens");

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
]) {
  assert.ok(html.includes(`id="${id}"`), `Missing DOM id="${id}" in site/index.html`);
}

// Verify calculator calibrated to live ptechstack budget benchmark (7 skills -> ~88.6%)
const bench = computeSavings({ skills: 7, turnsPerDay: 80, devs: 5, pricePerMillion: 3.0 });
assert.equal(bench.compactAlwaysOn, 377);
assert.equal(bench.monolithicAlwaysOn, 3317);
assert.ok(bench.pctSaved >= 88.0 && bench.pctSaved <= 89.5);
assert.ok(bench.yearlyUsdSaved > 900);

console.log(
  `Landing page verification PASSED (7-skill calibration: ${bench.monolithicAlwaysOn} -> ${bench.compactAlwaysOn} tokens, ${bench.pctSaved}% saved, ~$${Math.round(bench.yearlyUsdSaved)}/yr).`
);
