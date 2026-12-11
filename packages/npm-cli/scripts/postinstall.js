const { downloadReleaseBinaries } = require("../lib/installer");

if (process.env.PTECHSTACK_SKIP_DOWNLOAD === "1") {
  console.log("[ptechstack] Skipping binary download (PTECHSTACK_SKIP_DOWNLOAD=1).");
  process.exit(0);
}

downloadReleaseBinaries()
  .then(({ tag, installed }) => {
    console.log(
      `[ptechstack] Ready (${tag}): installed ${installed.length} native Rust binary(ies).`
    );
  })
  .catch((err) => {
    // Do not break offline npm installs; bin shim will retry lazily on first invocation.
    console.warn(
      `[ptechstack] Postinstall download deferred (${err.message}). Binaries will download automatically on first run.`
    );
  });
