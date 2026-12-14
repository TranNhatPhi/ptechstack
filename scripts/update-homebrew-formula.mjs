#!/usr/bin/env node
/**
 * Generates or updates deploy/homebrew/ptechstack.rb from a GitHub Release tag
 * and its published checksums-sha256.txt (supports local checksums file or live GitHub URL).
 *
 * Usage:
 *   node scripts/update-homebrew-formula.mjs --version 1.4.1 --checksums checksums-sha256.txt
 *   node scripts/update-homebrew-formula.mjs --version 1.4.1   (fetches from GitHub Release)
 */
import fs from "node:fs";
import path from "node:path";

const args = process.argv.slice(2);
function getArg(flag, fallback = "") {
  const idx = args.indexOf(flag);
  return idx !== -1 && args[idx + 1] ? args[idx + 1] : fallback;
}

const rawVersion = getArg("--version", "1.4.1").replace(/^v/, "");
const checksumsFile = getArg("--checksums", "");
const repo = getArg("--repo", "TranNhatPhi/ptechstack");
const outPath = path.resolve(
  getArg("--out", path.join("deploy", "homebrew", "ptechstack.rb"))
);

function parseChecksums(text) {
  const map = new Map();
  for (const line of text.split(/\r?\n/)) {
    const trimmed = line.trim();
    if (!trimmed) continue;
    const m = trimmed.match(/^([a-f0-9]{64})\s+\*?(.+)$/i);
    if (m) map.set(path.basename(m[2].trim()), m[1].toLowerCase());
  }
  return map;
}

async function loadChecksumText() {
  if (checksumsFile) {
    return fs.readFileSync(checksumsFile, "utf8");
  }
  const candidates = [
    `https://github.com/${repo}/releases/download/v${rawVersion}/checksums.txt`,
    `https://github.com/${repo}/releases/download/v${rawVersion}/checksums-sha256.txt`,
  ];
  let lastStatus = 0;
  for (const url of candidates) {
    const res = await fetch(url);
    if (res.ok) return res.text();
    lastStatus = res.status;
  }
  throw new Error(
    `Failed to fetch release checksums for v${rawVersion} (last HTTP ${lastStatus}). Tried checksums.txt and checksums-sha256.txt.`
  );
}

const text = await loadChecksumText();
const sums = parseChecksums(text);

const arm64 = sums.get("ptechstack-macos-arm64.tar.gz");
const x64Mac = sums.get("ptechstack-macos-x86_64.tar.gz");
const x64Linux = sums.get("ptechstack-linux-x86_64.tar.gz");

if (!arm64 || !x64Mac || !x64Linux) {
  throw new Error(
    `Missing required Unix checksums (arm64=${Boolean(arm64)}, mac_x64=${Boolean(x64Mac)}, linux_x64=${Boolean(x64Linux)})`
  );
}

const formula = `class Ptechstack < Formula
  desc "Multi-AI Engineering Workflow CLI & Token Optimization Engine (7+ AI platforms + MCP)"
  homepage "https://trannhatphi.github.io/ptechstack/"
  version "${rawVersion}"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/${repo}/releases/download/v#{version}/ptechstack-macos-arm64.tar.gz"
      sha256 "${arm64}"
    else
      url "https://github.com/${repo}/releases/download/v#{version}/ptechstack-macos-x86_64.tar.gz"
      sha256 "${x64Mac}"
    end
  end

  on_linux do
    if Hardware::CPU.intel?
      url "https://github.com/${repo}/releases/download/v#{version}/ptechstack-linux-x86_64.tar.gz"
      sha256 "${x64Linux}"
    end
  end

  def install
    bin.install "ptechstack"
    bin.install "ptechstack-api" if File.exist?("ptechstack-api")
    bin.install "ptechstack-worker" if File.exist?("ptechstack-worker")
  end

  test do
    assert_match "ptechstack", shell_output("#{bin}/ptechstack --version")
  end
end
`;

fs.mkdirSync(path.dirname(outPath), { recursive: true });
fs.writeFileSync(outPath, formula, "utf8");
console.log(`Updated Homebrew formula at ${outPath} for v${rawVersion}.`);
