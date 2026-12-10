# Ptechstack Team REST API (`apps/api`)

Pure-Rust **Axum 0.8** HTTP API server for Ptechstack teams, enforcing **Bearer Token auth** + **5-Role RBAC** (`Owner`, `Admin`, `Developer`, `Reviewer`, `Viewer`) and exposing structured **OpenTelemetry OTLP/JSON** traces.

## Quick Start

```bash
# Run against the current repository (default: http://127.0.0.1:8080)
cargo run -p ptechstack-api

# With Bearer token authentication and custom workspace path
PTECHSTACK_ROOT=/path/to/repo \
PTECHSTACK_API_HOST=0.0.0.0 \
PTECHSTACK_API_PORT=8080 \
PTECHSTACK_API_TOKEN="your-secret-token" \
cargo run -p ptechstack-api
```

## Environment Variables

| Variable | Default | Description |
| :--- | :--- | :--- |
| `PTECHSTACK_ROOT` | `.` | Path to the Ptechstack workspace root |
| `PTECHSTACK_API_HOST` | `127.0.0.1` | Bind address |
| `PTECHSTACK_API_PORT` | `8080` | TCP port |
| `PTECHSTACK_API_TOKEN` | *(unset)* | Optional Bearer token required in `Authorization: Bearer <token>` |

## Role-Based Access Control (RBAC)

Pass `X-Ptechstack-Role: owner | admin | developer | reviewer | viewer` (defaults to `developer`). Unauthorized actions return `403 Forbidden` and write an immutable audit entry to `.ptechstack/telemetry/audit.jsonl`.

## REST Endpoints

| Method | Endpoint | Required RBAC Action | Description |
| :--- | :--- | :--- | :--- |
| `GET` | `/health` | Public | Health check & version |
| `GET` | `/api/projects` | `ViewResults` | Workspace project configuration & installed packs |
| `GET` | `/api/skills` | `ViewResults` | Active merged skills from registry & community packs |
| `GET` | `/api/workflows` | `ViewResults` | Active workflow definitions & completion gates |
| `GET` | `/api/tasks` | `ViewResults` | List persisted task runs (`.ptechstack/runs/`) |
| `POST` | `/api/tasks` | `CreateTask` | Create a new Task Contract with `--tier` (`quick`/`standard`/`strict`) |
| `GET` | `/api/tasks/{id}` | `ViewResults` | Get task details & attached verification evidence |
| `POST` | `/api/tasks/{id}/approve` | `ApproveTask` | Record human plan approval (Reviewer/Admin/Owner only) |
| `POST` | `/api/tasks/{id}/cancel` | `CreateTask` | Cancel an active task through `WorkflowEngine` |
| `GET` | `/api/tasks/{id}/events` | `ViewResults` | Inspect full state transition history & audit events |
| `POST` | `/api/evaluations` | `ViewResults` | Execute 4-dimension Evaluation Benchmark and record OTel span |
| `GET` | `/api/telemetry/otlp` | `ViewResults` | Export traces in standard OpenTelemetry OTLP/JSON (`resourceSpans`) |

## Self-Hosted Docker & PostgreSQL Stack

The repository root includes [`migrations/001_initial_schema.sql`](../../migrations/001_initial_schema.sql) and [`docker-compose.yml`](../../docker-compose.yml) to launch PostgreSQL 16 (pre-migrated), the HTTP MCP server, and the Web Dashboard together:

```bash
docker compose up -d
```
