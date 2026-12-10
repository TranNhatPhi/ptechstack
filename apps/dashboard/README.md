# Ptechstack Local-First Web Dashboard

Zero-dependency local engineering dashboard and REST API serving all 5 Ptechstack control-plane views directly from your repository state (`.ptechstack/`, `registry/`, `CLAUDE.md`/`GEMINI.md`/`AGENTS.md`).

## Quick Start (Zero `npm install` Required)

```bash
node apps/dashboard/server.mjs --path . --port 4173
# Open http://127.0.0.1:4173
```

## Screens
1. **Workspace Overview** — Live token savings %, active skills, task counts, 4-AI adapter parity status, and Coordinator role routing.
2. **Task Execution Monitor** — Create Task Contracts (`quick` / `standard` / `strict`), trigger 1-click Human Plan Approval, and inspect verification evidence.
3. **Skill Registry** — Search & filter (`RO`/`RW`) skills and inspect lazy-loaded `SKILL.md` bodies.
4. **Workflow Explorer** — View multi-step pipelines and mandatory completion gates.
5. **Token Budget & Analytics** — Compare monolithic rules baseline vs. Progressive Disclosure index and inspect every lazy-loaded skill asset.

## REST API Endpoints
- `GET /api/overview`
- `GET /api/skills`
- `GET /api/workflows`
- `GET /api/tasks`
- `POST /api/tasks`
- `POST /api/tasks/:id/approve`
- `GET /api/budget`
