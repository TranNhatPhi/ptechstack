# Ptechstack MCP Server

Zero-dependency **Model Context Protocol (MCP)** server exposing Ptechstack's Progressive Disclosure skills, workflows, token budget auditing, task contracts, and independent review gates to any MCP-compatible AI client.

## Two Ways to Run

### Option A — Native Rust Binary (Recommended for Local Agents)
Built directly into `ptechstack` v0.4.0+ (zero Node/Python runtime needed):

```bash
ptechstack mcp --path /path/to/your-repo
```

### Option B — Node.js Dual-Transport Server (Stdio + HTTP for ChatGPT Web)
```bash
# Stdio mode
node adapters/chatgpt/mcp-server/index.mjs --path /path/to/your-repo

# HTTP mode (for ChatGPT Web Custom MCP connectors behind HTTPS/tunnel)
PTECHSTACK_MCP_TOKEN="your-secret" node adapters/chatgpt/mcp-server/index.mjs --http --port 8787 --path /path/to/your-repo
```

## Available MCP Tools (7)

| Tool | Purpose |
| --- | --- |
| `ptechstack.get_project_context` | Compact Progressive Disclosure index (rules, skill metadata, workflows, policies) |
| `ptechstack.search_skills` | Lazy-load matching `SKILL.md` bodies on demand |
| `ptechstack.get_workflow` | Fetch ordered steps, roles, approval & completion gates |
| `ptechstack.get_token_budget` | Measure always-on token footprint & per-turn savings |
| `ptechstack.create_task` | Create a Task Contract with adaptive tier (`quick` / `standard` / `strict`) |
| `ptechstack.get_task_status` | Inspect task state, assignments, and evidence report |
| `ptechstack.submit_review` | Record an independent read-only review verdict into evidence |

## Client Configuration Snippets

### Claude Code
```bash
claude mcp add ptechstack -- ptechstack mcp
```

### Claude Desktop (`claude_desktop_config.json`)
```json
{
  "mcpServers": {
    "ptechstack": {
      "command": "ptechstack",
      "args": ["mcp", "--path", "/path/to/your-repo"]
    }
  }
}
```

### Gemini CLI (`.gemini/settings.json`)
```json
{
  "mcpServers": {
    "ptechstack": {
      "command": "ptechstack",
      "args": ["mcp"]
    }
  }
}
```

### OpenAI Codex (`.codex/config.toml`)
```toml
[mcp_servers.ptechstack]
command = "ptechstack"
args = ["mcp"]
```
