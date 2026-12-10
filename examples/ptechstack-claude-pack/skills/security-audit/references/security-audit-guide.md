# Security Audit Reference Guide

Focus areas for `security-audit` across Claude Code, Gemini CLI, Codex, and ChatGPT Web:

1. **Secrets & Credentials**: Reject hardcoded API keys, `.env` edits, private keys, or token dumps in logs.
2. **Command & Injection Safety**: Inspect shell calls, SQL queries, path joins, and template rendering for untrusted input.
3. **Authorization & Boundaries**: Verify read-only roles cannot mutate state and destructive operations require explicit approval.
4. **Third-Party Packs**: Audit any executable files under `scripts/` before installing or running external packs.
