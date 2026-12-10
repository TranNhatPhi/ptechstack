import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const pluginXmlPath = path.join(
  __dirname,
  "src",
  "main",
  "resources",
  "META-INF",
  "plugin.xml"
);
const kotlinRoot = path.join(__dirname, "src", "main", "kotlin");

// 1. Validate Gradle config & plugin.xml
const buildGradle = fs.readFileSync(path.join(__dirname, "build.gradle.kts"), "utf8");
assert.ok(buildGradle.includes('version = "1.0.0"'));
assert.ok(buildGradle.includes("org.jetbrains.intellij.platform"));

const xml = fs.readFileSync(pluginXmlPath, "utf8");
assert.ok(xml.includes("<id>dev.ptechstack.jetbrains</id>"));
assert.ok(xml.includes("<version>1.0.0</version>"));

// 2. Collect all Kotlin source content to verify every declared class in plugin.xml exists
const kotlinFiles = [];
function walk(dir) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) walk(full);
    else if (entry.name.endsWith(".kt")) kotlinFiles.push(full);
  }
}
walk(kotlinRoot);
assert.ok(kotlinFiles.length >= 3, "Expected at least 3 Kotlin source files");

const allKotlin = kotlinFiles.map((f) => fs.readFileSync(f, "utf8")).join("\n");

const classMatches = [
  ...xml.matchAll(/(?:class|factoryClass|implementation)="([^"]+)"/g),
].map((m) => m[1]);

assert.ok(classMatches.length >= 6, "Expected toolWindow, statusBarWidgetFactory, and 4 actions");

for (const fqcn of classMatches) {
  const simpleName = fqcn.split(".").pop();
  assert.ok(
    allKotlin.includes(`class ${simpleName}`),
    `plugin.xml references '${fqcn}' but 'class ${simpleName}' was not found in Kotlin sources`
  );
}

console.log(
  `JetBrains Plugin verification PASSED (${classMatches.length} plugin.xml bindings verified across ${kotlinFiles.length} Kotlin files).`
);
