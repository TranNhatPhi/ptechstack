# Ptechstack JetBrains IDE Plugin (`v1.0.0`)

Native JetBrains Platform Plugin for **IntelliJ IDEA**, **WebStorm**, **PyCharm**, **RustRover**, and **GoLand**:
- **Tool Window (`Ptechstack`)**: Live view of synced AI adapters (`CLAUDE.md`, `GEMINI.md`, `AGENTS.md`, ChatGPT Web), always-on token footprint, Skills, and Workflows.
- **Status Bar Widget**: Displays real-time token overhead and triggers `ptechstack budget` on click.
- **Tools → Ptechstack Menu Actions**:
  - `Run Doctor & Auto-Fix (Grade A)`
  - `Sync All 4 AI Adapters (Compact)`
  - `Show Token Budget Report`
  - `Run Evaluation Benchmark`

## Build & Verify

```bash
# Verify plugin.xml & Kotlin class integrity (zero JDK needed)
node extensions/jetbrains/test.mjs

# Build distributable JetBrains plugin ZIP (requires JDK 17+)
cd extensions/jetbrains && ./gradlew buildPlugin
```
