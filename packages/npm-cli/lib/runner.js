const fs = require("node:fs");
const { spawnSync } = require("node:child_process");
const { binaryPath, downloadReleaseBinaries } = require("./installer");

async function runBinary(binName, args) {
  const override = process.env.PTECHSTACK_BINARY_OVERRIDE;
  let target = override && fs.existsSync(override) ? override : binaryPath(binName);

  if (!fs.existsSync(target)) {
    try {
      await downloadReleaseBinaries({ quiet: false });
    } catch (err) {
      console.error(
        `[ptechstack] Could not download prebuilt binary for '${binName}': ${err.message}`
      );
      console.error(
        `[ptechstack] Install directly via https://github.com/TranNhatPhi/ptechstack or check network access.`
      );
      process.exit(1);
    }
  }

  if (!fs.existsSync(target)) {
    console.error(`[ptechstack] Binary not found at ${target}`);
    process.exit(1);
  }

  const result = spawnSync(target, args, { stdio: "inherit" });
  if (result.error) {
    console.error(`[ptechstack] Failed to launch ${binName}: ${result.error.message}`);
    process.exit(1);
  }
  process.exit(result.status ?? 1);
}

module.exports = { runBinary };
