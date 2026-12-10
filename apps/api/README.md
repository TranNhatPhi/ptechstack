# Ptechstack Team REST API (`apps/api`)

Pure-Rust **Axum 0.8** HTTP API server for Ptechstack teams, featuring:
- **PostgreSQL 16 Persistence (`DATABASE_URL`)** synced against [`migrations/001_initial_schema.sql`](../../migrations/001_initial_schema.sql) with seamless local fallback
- **Bearer Token + OIDC JWT (HS256) + GitHub OAuth SSO** with org/group-to-RBAC role mapping
- **5-Role RBAC** (`Owner`, `Admin`, `Developer`, `Reviewer`, `Viewer`) & immutable audit logs
- **OpenTelemetry OTLP/JSON** trace export (`/api/telemetry/otlp`)

## Quick Start

```bash
# Installed automatically alongside `ptechstack` via install.ps1 / install.sh (v0.8+)
ptechstack-api

# Or build/run from source with PostgreSQL + OIDC SSO
DATABASE_URL="postgres://ptechstack:ptechstack_dev@127.0.0.1:5432/ptechstack" \
PTECHSTACK_OIDC_ISSUER="https://sso.your-org.com" \
PTECHSTACK_OIDC_AUDIENCE="ptechstack-api" \
PTECHSTACK_OIDC_HMAC_SECRET="your-signing-secret" \
PTECHSTACK_SSO_ROLE_MAP="org-admins=admin,reviewers=reviewer,engineers=developer" \
cargo run -p ptechstack-api
```

## Environment Variables

| Variable | Default | Description |
| :--- | :--- | :--- |
| `PTECHSTACK_ROOT` | `.` | Path to the Ptechstack workspace root |
| `PTECHSTACK_API_HOST` | `127.0.0.1` | Bind address |
| `PTECHSTACK_API_PORT` | `8080` | TCP port |
| `DATABASE_URL` | *(unset)* | Optional PostgreSQL URI (`postgres://user:pass@host:5432/ptechstack`) |
| `PTECHSTACK_API_TOKEN` | *(unset)* | Static Bearer token (`Authorization: Bearer <token>`) |
| `PTECHSTACK_OIDC_ISSUER` | *(unset)* | Expected JWT `iss` claim |
| `PTECHSTACK_OIDC_AUDIENCE` | *(unset)* | Expected JWT `aud` claim |
| `PTECHSTACK_OIDC_HMAC_SECRET` | *(unset)* | HS256 signing secret for OIDC JWT verification |
| `PTECHSTACK_SSO_ROLE_MAP` | *(unset)* | Comma-separated group→role map (e.g. `admins=admin,reviewers=reviewer`) |
| `GITHUB_OAUTH_CLIENT_ID` | *(unset)* | GitHub OAuth App Client ID exposed via `/api/auth/providers` |
| `GITHUB_OAUTH_CALLBACK_URL` | *(unset)* | Optional GitHub OAuth callback URL |

## REST Endpoints

| Method | Endpoint | Required RBAC Action | Description |
| :--- | :--- | :--- | :--- |
| `GET` | `/health` | Public | Health check, storage mode (`postgres+local` / `local`), & auth modes |
| `GET` | `/api/auth/providers` | Public | Active auth modes, OIDC metadata, and GitHub OAuth authorize URL |
| `GET` | `/api/auth/whoami` | `ViewResults` | Resolved authenticated identity, effective role, and allowed actions |
| `GET` | `/api/projects` | `ViewResults` | Workspace project configuration & installed packs |
| `GET` | `/api/skills` | `ViewResults` | Active merged skills from registry & community packs |
| `GET` | `/api/workflows` | `ViewResults` | Active workflow definitions & completion gates |
| `GET` | `/api/tasks` | `ViewResults` | List persisted task runs |
| `POST` | `/api/tasks` | `CreateTask` | Create a Task Contract (synced to PostgreSQL when `DATABASE_URL` is set) |
| `GET` | `/api/tasks/{id}` | `ViewResults` | Get task details & attached verification evidence |
| `POST` | `/api/tasks/{id}/approve` | `ApproveTask` | Record human plan approval (Reviewer/Admin/Owner only) |
| `POST` | `/api/tasks/{id}/cancel` | `CreateTask` | Cancel an active task through `WorkflowEngine` |
| `GET` | `/api/tasks/{id}/events` | `ViewResults` | Inspect full state transition history & audit events |
| `POST` | `/api/evaluations` | `ViewResults` | Run 4-dimension Evaluation Benchmark & persist to PostgreSQL |
| `GET` | `/api/telemetry/otlp` | `ViewResults` | Export traces in standard OpenTelemetry OTLP/JSON (`resourceSpans`) |

## Self-Hosted Docker & PostgreSQL Stack

Launch **PostgreSQL 16** (pre-migrated), the **Axum Team API (`Dockerfile.api`)**, the **HTTP MCP Server**, and the **Web Dashboard** together:

```bash
docker compose up -d
```
