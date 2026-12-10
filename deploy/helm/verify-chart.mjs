import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const chartDir = path.join(__dirname, "ptechstack");
const templatesDir = path.join(chartDir, "templates");

// 1. Validate Chart.yaml & values.yaml
const chartYaml = fs.readFileSync(path.join(chartDir, "Chart.yaml"), "utf8");
assert.ok(chartYaml.includes("apiVersion: v2"), "Chart.yaml must be Helm apiVersion v2");
assert.ok(chartYaml.includes("name: ptechstack"));
assert.ok(chartYaml.includes("version: 1.0.0"));

const valuesYaml = fs.readFileSync(path.join(chartDir, "values.yaml"), "utf8");
for (const key of ["postgres:", "api:", "worker:", "mcpHttp:", "dashboard:", "autoscaling:", "ingress:", "securityContext:"]) {
  assert.ok(valuesYaml.includes(key), `values.yaml missing section '${key}'`);
}

// 2. Validate required templates exist and have balanced Go template delimiters
const requiredTemplates = [
  "_helpers.tpl",
  "secret.yaml",
  "postgres-statefulset.yaml",
  "api-deployment.yaml",
  "worker-deployment.yaml",
  "dashboard-deployment.yaml",
  "mcp-deployment.yaml",
  "hpa.yaml",
  "ingress.yaml",
];

for (const file of requiredTemplates) {
  const full = path.join(templatesDir, file);
  assert.ok(fs.existsSync(full), `Missing Helm template: ${file}`);
  const content = fs.readFileSync(full, "utf8");
  const opens = (content.match(/\{\{/g) || []).length;
  const closes = (content.match(/\}\}/g) || []).length;
  assert.equal(opens, closes, `Unbalanced Go template braces in ${file}: ${opens} vs ${closes}`);
}

// 3. Security & production readiness assertions
const apiTpl = fs.readFileSync(path.join(templatesDir, "api-deployment.yaml"), "utf8");
assert.ok(apiTpl.includes("livenessProbe:"), "API Deployment must define livenessProbe");
assert.ok(apiTpl.includes("readinessProbe:"), "API Deployment must define readinessProbe");
assert.ok(apiTpl.includes("runAsNonRoot:"), "API Deployment must enforce runAsNonRoot");

const workerTpl = fs.readFileSync(path.join(templatesDir, "worker-deployment.yaml"), "utf8");
assert.ok(workerTpl.includes("runAsNonRoot:"), "Worker Deployment must enforce runAsNonRoot");

console.log(
  `Kubernetes Helm Chart verification PASSED (${requiredTemplates.length} templates, securityContext & probes verified).`
);
