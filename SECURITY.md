# Security Policy

## Core Security Principles

Universal Pstack distinguishes **Instructions** (prompts/skills) from **Policies** (hard boundaries enforced in code):

- Never commit provider API keys or secrets in project config or skills.
- Review agents must run in `read_only: true` mode by default.
- Third-party packs installed via `pstack install` are validated before being registered; always audit external scripts (`scripts/`) from untrusted repositories before executing them.

## Reporting a Vulnerability

Please do **not** open a public issue for security vulnerabilities. Report them privately via GitHub Security Advisories on this repository with reproduction steps and impact details.
