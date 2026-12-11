const crypto = require("node:crypto");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { execFileSync } = require("node:child_process");

const PKG = require("../package.json");
const DEFAULT_REPO = "TranNhatPhi/ptechstack";

function resolveArtifact(platform = process.platform, arch = process.arch) {
  if (platform === "win32") {
    if (arch === "x64") {
      return {
        artifact: "ptechstack-windows-x86_64.zip",
        ext: "zip",
        exeSuffix: ".exe",
      };
    }
    throw new Error(`Unsupported Windows architecture: ${arch} (expected x64)`);
  }
  if (platform === "darwin") {
    if (arch === "arm64") {
      return {
        artifact: "ptechstack-macos-arm64.tar.gz",
        ext: "tar.gz",
        exeSuffix: "",
      };
    }
    if (arch === "x64") {
      return {
        artifact: "ptechstack-macos-x86_64.tar.gz",
        ext: "tar.gz",
        exeSuffix: "",
      };
    }
    throw new Error(`Unsupported macOS architecture: ${arch}`);
  }
  if (platform === "linux") {
    if (arch === "x64") {
      return {
        artifact: "ptechstack-linux-x86_64.tar.gz",
        ext: "tar.gz",
        exeSuffix: "",
      };
    }
    throw new Error(`Unsupported Linux architecture: ${arch} (expected x64)`);
  }
  throw new Error(`Unsupported OS platform: ${platform}`);
}

function sha256Buffer(buf) {
  return crypto.createHash("sha256").update(buf).digest("hex").toLowerCase();
}

function verifyChecksum(buffer, checksumsText, artifactName) {
  const lines = String(checksumsText || "").split(/\r?\n/);
  const escaped = artifactName.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const pattern = new RegExp(`^([a-fA-F0-9]{64})\\s+\\*?${escaped}$`);
  for (const line of lines) {
    const match = line.trim().match(pattern);
    if (match) {
      const expected = match[1].toLowerCase();
      const actual = sha256Buffer(buffer);
      if (expected !== actual) {
        throw new Error(
          `SHA-256 checksum mismatch for ${artifactName}: expected ${expected}, got ${actual}`
        );
      }
      return { verified: true, sha256: actual };
    }
  }
  return { verified: false, sha256: sha256Buffer(buffer) };
}

async function fetchBuffer(url) {
  const res = await fetch(url, {
    redirect: "follow",
    headers: { "User-Agent": `ptechstack-npm/${PKG.version}` },
  });
  if (!res.ok) {
    throw new Error(`HTTP ${res.status} downloading ${url}`);
  }
  return Buffer.from(await res.arrayBuffer());
}

async function resolveReleaseTag(repo, preferredVersion) {
  if (process.env.PTECHSTACK_VERSION) {
    return process.env.PTECHSTACK_VERSION.startsWith("v")
      ? process.env.PTECHSTACK_VERSION
      : `v${process.env.PTECHSTACK_VERSION}`;
  }
  const exactTag = `v${preferredVersion}`;
  // Check whether exact tag release exists first; fall back to /releases/latest redirect.
  try {
    const head = await fetch(
      `https://github.com/${repo}/releases/tag/${exactTag}`,
      { method: "HEAD", redirect: "follow" }
    );
    if (head.ok) return exactTag;
  } catch {
    // Fall through to latest lookup
  }
  const latestRes = await fetch(`https://github.com/${repo}/releases/latest`, {
    method: "GET",
    redirect: "manual",
  });
  const loc = latestRes.headers.get("location") || "";
  const m = loc.match(/\/tag\/([^/\s]+)$/);
  if (m) return m[1];
  return exactTag;
}

function vendorDir() {
  return path.join(__dirname, "..", "vendor");
}

function binaryPath(name, platform = process.platform) {
  const suffix = platform === "win32" ? ".exe" : "";
  return path.join(vendorDir(), `${name}${suffix}`);
}

function extractArchive(archivePath, ext, destDir) {
  fs.mkdirSync(destDir, { recursive: true });
  if (ext === "zip") {
    execFileSync(
      "powershell",
      [
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        `Expand-Archive -Path '${archivePath.replace(/'/g, "''")}' -DestinationPath '${destDir.replace(/'/g, "''")}' -Force`,
      ],
      { stdio: "pipe" }
    );
  } else {
    execFileSync("tar", ["-xzf", archivePath, "-C", destDir], {
      stdio: "pipe",
    });
  }
}

async function downloadReleaseBinaries({
  repo = process.env.PTECHSTACK_REPO || DEFAULT_REPO,
  version = PKG.version,
  destDir = vendorDir(),
  quiet = false,
} = {}) {
  const { artifact, ext, exeSuffix } = resolveArtifact();
  const tag = await resolveReleaseTag(repo, version);
  const baseUrl = `https://github.com/${repo}/releases/download/${tag}`;

  if (!quiet) {
    console.log(`[ptechstack] Downloading ${tag} (${artifact})...`);
  }

  const archiveBuf = await fetchBuffer(`${baseUrl}/${artifact}`);

  try {
    const checksumsBuf = await fetchBuffer(`${baseUrl}/checksums.txt`);
    const check = verifyChecksum(
      archiveBuf,
      checksumsBuf.toString("utf8"),
      artifact
    );
    if (!quiet && check.verified) {
      console.log("[ptechstack] Verified SHA-256 checksum.");
    }
  } catch (err) {
    if (String(err.message || "").includes("checksum mismatch")) {
      throw err;
    }
  }

  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "ptechstack-npm-"));
  try {
    const archivePath = path.join(tmpDir, artifact);
    fs.writeFileSync(archivePath, archiveBuf);
    const extractDir = path.join(tmpDir, "extract");
    extractArchive(archivePath, ext, extractDir);

    fs.mkdirSync(destDir, { recursive: true });
    const installed = [];
    for (const baseName of [
      "ptechstack",
      "ptechstack-api",
      "ptechstack-worker",
    ]) {
      const fileName = `${baseName}${exeSuffix}`;
      const src = path.join(extractDir, fileName);
      if (fs.existsSync(src)) {
        const dst = path.join(destDir, fileName);
        fs.copyFileSync(src, dst);
        if (process.platform !== "win32") {
          fs.chmodSync(dst, 0o755);
        }
        installed.push(dst);
      }
    }
    if (installed.length === 0) {
      throw new Error(`No ptechstack binaries found inside ${artifact}`);
    }
    return { tag, artifact, installed };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

module.exports = {
  resolveArtifact,
  verifyChecksum,
  sha256Buffer,
  vendorDir,
  binaryPath,
  downloadReleaseBinaries,
};
