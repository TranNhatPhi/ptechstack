# Ptechstack VS Code / Cursor / Windsurf Extension

Zero-dependency IDE bridge bringing **Ptechstack** directly into **VS Code**, **Cursor**, and **Windsurf**:
- **Live Status Bar**: Displays synced AI adapters (`4/4 AIs`) and always-on token footprint (`~377 tok`).
- **Sidebar Activity View (`Ptechstack Explorer`)**: Inspect workspace Skills, Workflows, and active Task Contracts.
- **Command Palette Integration**:
  - `Ptechstack: Run Doctor & Auto-Fix (Grade A)`
  - `Ptechstack: Sync All 4 AI Adapters (Compact)`
  - `Ptechstack: Show Token Budget Report`
  - `Ptechstack: Run Evaluation Benchmark`
  - `Ptechstack: Open Local Web Dashboard`
  - `Ptechstack: Refresh Sidebar Explorer`

## Local Development / Packaging

```bash
# Verify extension manifest, TreeDataProvider & command registrations
node extensions/vscode/test.mjs

# Package as a .vsix for VS Code / Cursor / Windsurf
cd extensions/vscode && npx @vscode/vsce package
```
