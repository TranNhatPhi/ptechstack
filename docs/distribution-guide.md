# Ptechstack Distribution & Packaging Guide (NPM, GitHub Marketplace, VS Code, Homebrew, crates.io)

This guide covers all official distribution channels for **Ptechstack** (`v1.4+`).

---

## 1. NPM / `npx` (Live: `ptechstack`)
```powershell
cd packages/npm-cli
npm publish --access public
```
Users run anywhere: `npx -y ptechstack doctor --fix` or `npm install -g ptechstack`.

---

## 2. GitHub Actions Marketplace (Live: `TranNhatPhi/ptechstack@v1.4.1`)
Already configured via [`action.yml`](../action.yml). On each new release tag, tick **"Publish this Action to the GitHub Marketplace"** (`Code quality` + `Continuous integration`).

---

## 3. VS Code / Cursor / Windsurf Extension (`.vsix`)

### Build `.vsix` locally (zero Rust required — Node.js only)
```powershell
cd extensions/vscode
npm run package
# Output: ptechstack-vscode-1.4.0.vsix
```

### Publish to Visual Studio Marketplace & Open VSX (Cursor / Windsurf)
1. **Visual Studio Marketplace**:
   - Create a Personal Access Token (PAT) in Azure DevOps with `Marketplace (Manage)` scope.
   - Run:
     ```powershell
     npx -y @vscode/vsce login trannhatphi
     npx -y @vscode/vsce publish --no-dependencies
     ```
2. **Open VSX Registry** (powers Cursor, Windsurf, VSCodium):
   - Create a token at `https://open-vsx.org/user-settings/tokens`.
   - Run:
     ```powershell
     npx -y ovsx publish ptechstack-vscode-1.4.0.vsix -p <OPEN_VSX_TOKEN>
     ```

---

## 4. Homebrew Tap (`brew install TranNhatPhi/tap/ptechstack`)

1. Create a public GitHub repo named **`TranNhatPhi/homebrew-tap`** (with a `Formula/` directory).
2. Auto-fill the live SHA-256 checksums for the latest release:
   ```powershell
   node scripts/update-homebrew-formula.mjs --version 1.4.1
   ```
3. Copy `deploy/homebrew/ptechstack.rb` into `TranNhatPhi/homebrew-tap/Formula/ptechstack.rb` and push!
4. macOS & Linux users can immediately install with:
   ```bash
   brew tap TranNhatPhi/tap
   brew install ptechstack
   ```

---

## 5. `crates.io` (`cargo install ptechstack-cli`)

All 8 crates in `Cargo.toml` include full `crates.io` metadata (`description`, `license`, `repository`, `homepage`, `keywords`, `categories`) and versioned workspace dependencies.

From any machine with Rust/Cargo installed (or a GitHub Actions manual workflow):
```powershell
cargo login <CRATES_IO_TOKEN>
.\scripts\publish-crates.ps1 -DryRun
.\scripts\publish-crates.ps1
```
*(Bonus: hitting 2,000 `crates.io` downloads or 50 GitHub stars qualifies Ptechstack to re-open `rust-unofficial/awesome-rust#3188`!)*
