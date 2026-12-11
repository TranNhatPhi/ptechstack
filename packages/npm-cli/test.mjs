import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const require = createRequire(import.meta.url);
const pkg = require("./package.json");
const { resolveArtifact, verifyChecksum, sha256Buffer } = require("./lib/installer.js");

// 1. Validate package.json metadata & bin shims
assert.equal(pkg.name, "ptechstack");
assert.equal(Object.keys(pkg.bin).length, 3);
for (const rel of Object.values(pkg.bin)) {
  const full = path.join(__dirname, rel);
  assert.ok(fs.existsSync(full), `Missing bin shim: ${rel}`);
  assert.ok(
    fs.readFileSync(full, "utf8").startsWith("#!/usr/bin/env node"),
    `Bin shim ${rel} must start with node shebang`
  );
}

// 2. Validate OS/Arch artifact matrix
assert.equal(resolveArtifact("win32", "x64").artifact, "ptechstack-windows-x86_64.zip");
assert.equal(resolveArtifact("darwin", "arm64").artifact, "ptechstack-macos-arm64.tar.gz");
assert.equal(resolveArtifact("darwin", "x64").artifact, "ptechstack-macos-x86_64.tar.gz");
assert.equal(resolveArtifact("linux", "x64").artifact, "ptechstack-linux-x86_64.tar.gz");
assert.throws(() => resolveArtifact("freebsd", "x64"), /Unsupported OS/);

// 3. Validate SHA-256 checksum verification & tamper rejection
const sample = Buffer.from("ptechstack-binary-archive-bytes");
const hash = sha256Buffer(sample);
const checksumsTxt = `${hash}  ptechstack-linux-x86_64.tar.gz\n`;
const ok = verifyChecksum(sample, checksumsTxt, "ptechstack-linux-x86_64.tar.gz");
assert.equal(ok.verified, true);
assert.equal(ok.sha256, hash);

const tampered = Buffer.from("ptechstack-tampered-bytes");
assert.throws(
  () => verifyChecksum(tampered, checksumsTxt, "ptechstack-linux-x86_64.tar.gz"),
  /checksum mismatch/
);

// 4. End-to-end bin shim smoke test using node itself as a stub binary via PTECHSTACK_BINARY_OVERRIDE
const out = execFileSync(
  process.execPath,
  [path.join(__dirname, "bin", "ptechstack.js"), "--version"],
  {
    env: { ...process.env, PTECHSTACK_BINARY_OVERRIDE: process.execPath },
    encoding: "utf8",
  }
);
assert.ok(out.trim().startsWith("v"), `Expected stub binary output, got '${out}'`);

console.log(
  `NPM CLI package tests PASSED (3 bin shims, 4 OS/arch targets, SHA-256 verification & runner verified).`
);
