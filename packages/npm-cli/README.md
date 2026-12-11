# Ptechstack (`npm install -g ptechstack` / `npx ptechstack`)

Official zero-dependency **NPM wrapper** for **[Ptechstack](https://github.com/TranNhatPhi/ptechstack)** — a pure-Rust Multi-AI Engineering Workflow Platform & Token Optimization Engine for **Claude Code**, **Gemini CLI**, **OpenAI Codex**, and **ChatGPT Web**.

Installs all 3 prebuilt native Rust binaries (`ptechstack`, `ptechstack-api`, `ptechstack-worker`) with **SHA-256 verification** — no Rust toolchain required.

## Quick Start

```bash
# Already have a bloated CLAUDE.md or .cursorrules? Split into lazy skills in 1 command:
npx ptechstack import ./CLAUDE.md --dry-run
npx ptechstack import ./CLAUDE.md

# Or diagnose & auto-fix any repo
npx ptechstack doctor --fix
npx ptechstack budget

# Or install globally
npm install -g ptechstack

# Add official skill packs with short aliases
ptechstack add core
ptechstack add claude
ptechstack add nextjs
ptechstack add python-ai
ptechstack add rust
ptechstack sync --compact
```

## MCP Server Config (Claude Desktop / Cursor / Windsurf)

```json
{
  "mcpServers": {
    "ptechstack": {
      "command": "npx",
      "args": ["-y", "ptechstack", "mcp"]
    }
  }
}
```

## Links
- **GitHub**: https://github.com/TranNhatPhi/ptechstack
- **Interactive Token & USD Savings Calculator**: https://trannhatphi.github.io/ptechstack
- **License**: MIT
