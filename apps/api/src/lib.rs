pub mod auth;
pub mod db;
pub mod workers;

use crate::auth::{parse_role_str, role_to_str, AuthConfig, AuthIdentity};
use crate::db::PostgresRepo;
use crate::workers::{WorkerJobStatus, WorkerStore};
use axum::extract::{Path as AxumPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use ptechstack_core::{
    CheckResult, EvidenceReport, ProjectConfig, TaskContract, TaskRun, TaskState, WorkflowTier,
};
use ptechstack_eval::EvaluationEngine;
use ptechstack_policy::{
    PrincipalKind, RbacAction, RbacEnforcer, ResourceScope, WorkspaceRole,
};
use ptechstack_registry::{load_marketplace_index, Registry};
use ptechstack_workflow::{
    build_handoff_packet, detect_git_head_sha, TaskStore, TelemetryLogger, WorkflowEngine,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone)]
pub struct ApiState {
    pub project_root: PathBuf,
    pub auth: AuthConfig,
    pub db: Option<Arc<PostgresRepo>>,
}

impl ApiState {
    pub fn new(project_root: PathBuf, api_token: Option<String>) -> Self {
        Self {
            project_root,
            auth: AuthConfig {
                api_token,
                ..Default::default()
            },
            db: None,
        }
    }

    pub fn with_config(
        project_root: PathBuf,
        auth: AuthConfig,
        db: Option<Arc<PostgresRepo>>,
    ) -> Self {
        Self {
            project_root,
            auth,
            db,
        }
    }

    fn load_config(&self) -> ProjectConfig {
        let cfg_path = self.project_root.join("ptechstack.yaml");
        if cfg_path.is_file() {
            if let Ok(raw) = fs::read_to_string(cfg_path) {
                if let Ok(cfg) = serde_yaml::from_str::<ProjectConfig>(&raw) {
                    return cfg;
                }
            }
        }
        ProjectConfig::default()
    }

    fn load_registry(&self, config: &ProjectConfig) -> Registry {
        let mut merged = Registry::default();
        for pack in &config.installed_packs {
            let pack_root = self
                .project_root
                .join(".ptechstack")
                .join("packs")
                .join(&pack.name);
            let eff = match &pack.subdir {
                Some(sub) => pack_root.join(sub),
                None => pack_root,
            };
            if eff.is_dir() {
                if let Ok(reg) = Registry::load_from_dir(&eff) {
                    merged.merge(reg);
                }
            }
        }
        for candidate in [
            self.project_root.join(&config.registry_dir),
            self.project_root.join("registry"),
        ] {
            if candidate.is_dir() {
                if let Ok(reg) = Registry::load_from_dir(&candidate) {
                    merged.merge(reg);
                }
            }
        }
        merged
    }

    async fn record_audit(
        &self,
        actor: &str,
        role: &str,
        action: &str,
        target: &str,
        outcome: &str,
        details: &str,
    ) {
        let _ = TelemetryLogger::new(&self.project_root).record_audit(
            actor, role, action, target, outcome, details,
        );
        if let Some(pg) = &self.db {
            let _ = pg
                .record_audit(actor, role, action, target, outcome, details)
                .await;
        }
    }
}

pub fn build_router(state: Arc<ApiState>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/auth/providers", get(get_auth_providers))
        .route("/api/auth/whoami", get(whoami))
        .route("/api/projects", get(get_projects))
        .route("/api/skills", get(get_skills))
        .route("/api/workflows", get(get_workflows))
        .route("/api/tasks", get(list_tasks).post(create_task))
        .route("/api/tasks/{id}", get(get_task))
        .route("/api/tasks/{id}/approve", post(approve_task))
        .route("/api/tasks/{id}/cancel", post(cancel_task))
        .route("/api/tasks/{id}/events", get(get_task_events))
        .route("/api/tasks/{id}/handoff", get(get_task_handoff))
        .route("/api/evaluations", post(run_evaluation))
        .route("/api/telemetry/otlp", get(export_otlp))
        .route("/api/marketplace", get(get_marketplace))
        .route("/api/workers", get(list_workers_and_jobs))
        .route("/api/workers/register", post(register_worker))
        .route("/api/workers/jobs", post(enqueue_worker_job))
        .route("/api/workers/claim", post(claim_worker_job))
        .route("/api/workers/jobs/{id}/heartbeat", post(heartbeat_worker_job))
        .route("/api/workers/jobs/{id}/complete", post(complete_worker_job))
        .with_state(state)
}

async fn authenticate_and_authorize(
    state: &ApiState,
    headers: &HeaderMap,
    action: RbacAction,
) -> Result<(AuthIdentity, WorkspaceRole), Response> {
    let bearer = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(str::trim);

    let (principal_kind, identity, role) = if let Some(token) = bearer {
        if state.auth.worker_token.as_deref() == Some(token) {
            (
                PrincipalKind::Worker,
                AuthIdentity {
                    subject: "worker-token".to_string(),
                    email: None,
                    auth_method: "worker_token".to_string(),
                    role: "developer".to_string(),
                    groups: vec!["workers".to_string()],
                },
                WorkspaceRole::Developer,
            )
        } else if state.auth.api_token.as_deref() == Some(token) {
            // PS-002 Fix: NEVER trust client-supplied X-Ptechstack-Role header when authenticated via API token.
            let role = state.auth.api_token_role.unwrap_or(WorkspaceRole::Developer);
            (
                PrincipalKind::Service,
                AuthIdentity {
                    subject: "api-token".to_string(),
                    email: None,
                    auth_method: "bearer_token".to_string(),
                    role: role_to_str(role).to_string(),
                    groups: Vec::new(),
                },
                role,
            )
        } else if state.auth.oidc_hmac_secret.is_some() {
            let (id, r) = state.auth.verify_oidc_jwt(token).map_err(|err| {
                (
                    StatusCode::UNAUTHORIZED,
                    Json(json!({ "error": format!("OIDC authentication failed: {err}") })),
                )
                    .into_response()
            })?;
            (PrincipalKind::User, id, r)
        } else {
            return Err((
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error": "Unauthorized: invalid Bearer token" })),
            )
                .into_response());
        }
    } else if state.auth.requires_auth() {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Unauthorized: missing Authorization Bearer header" })),
        )
            .into_response());
    } else {
        let role = parse_header_role(headers)?;
        (
            PrincipalKind::User,
            AuthIdentity {
                subject: "local-dev".to_string(),
                email: None,
                auth_method: "local_header".to_string(),
                role: role_to_str(role).to_string(),
                groups: Vec::new(),
            },
            role,
        )
    };

    let scope = ResourceScope::default();
    if let Err(err) = RbacEnforcer::check_scoped(principal_kind, role, &scope, action, &scope) {
        state
            .record_audit(
                &identity.subject,
                role_to_str(role),
                &format!("{action:?}"),
                "api",
                "denied",
                &err.to_string(),
            )
            .await;
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({ "error": err.to_string() })),
        )
            .into_response());
    }

    Ok((identity, role))
}

fn parse_header_role(headers: &HeaderMap) -> Result<WorkspaceRole, Response> {
    let role_hdr = headers
        .get("x-ptechstack-role")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("developer");

    parse_role_str(role_hdr).ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": format!("Invalid X-Ptechstack-Role '{role_hdr}'") })),
        )
            .into_response()
    })
}

async fn health(State(state): State<Arc<ApiState>>) -> Json<Value> {
    let db_connected = match &state.db {
        Some(pg) => pg.ping().await,
        None => false,
    };
    Json(json!({
        "status": "ok",
        "service": "ptechstack-api",
        "version": env!("CARGO_PKG_VERSION"),
        "storage": if state.db.is_some() { "postgres+local" } else { "local" },
        "db_connected": db_connected,
        "auth_modes": state.auth.active_modes()
    }))
}

async fn get_auth_providers(State(state): State<Arc<ApiState>>) -> Json<Value> {
    Json(json!({
        "auth_required": state.auth.requires_auth(),
        "modes": state.auth.active_modes(),
        "oidc": {
            "enabled": state.auth.oidc_hmac_secret.is_some(),
            "issuer": state.auth.oidc_issuer,
            "audience": state.auth.oidc_audience,
            "mapped_groups": state.auth.sso_role_map.len()
        },
        "github_oauth": {
            "enabled": state.auth.github_client_id.is_some(),
            "status": "authorize_url_only",
            "authorize_url": state.auth.github_authorize_url(),
            "note": "Use OIDC JWT (PTECHSTACK_OIDC_HMAC_SECRET) or an OAuth reverse proxy for callback token exchange."
        }
    }))
}

async fn whoami(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
) -> Result<Json<Value>, Response> {
    let (identity, role) =
        authenticate_and_authorize(&state, &headers, RbacAction::ViewResults).await?;
    let all_actions = [
        RbacAction::ViewResults,
        RbacAction::CreateTask,
        RbacAction::SyncAdapters,
        RbacAction::SubmitReview,
        RbacAction::ApproveTask,
        RbacAction::ManagePacks,
        RbacAction::ManageWorkspace,
    ];
    let allowed_actions: Vec<String> = all_actions
        .iter()
        .filter(|&&a| RbacEnforcer::check(role, a).is_ok())
        .map(|a| format!("{a:?}"))
        .collect();

    Ok(Json(json!({
        "identity": identity,
        "allowed_actions": allowed_actions
    })))
}

async fn get_projects(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
) -> Result<Json<Value>, Response> {
    authenticate_and_authorize(&state, &headers, RbacAction::ViewResults).await?;
    let cfg = state.load_config();
    Ok(Json(json!({
        "projects": [{
            "name": cfg.project_name,
            "description": cfg.description,
            "adapters": cfg.adapters,
            "installed_packs": cfg.installed_packs
        }]
    })))
}

async fn get_skills(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
) -> Result<Json<Value>, Response> {
    authenticate_and_authorize(&state, &headers, RbacAction::ViewResults).await?;
    let cfg = state.load_config();
    let reg = state.load_registry(&cfg);
    let skills: Vec<Value> = reg
        .skills
        .values()
        .map(|s| {
            json!({
                "name": s.name(),
                "version": s.frontmatter.version,
                "read_only": s.is_read_only(),
                "description": s.frontmatter.description.trim()
            })
        })
        .collect();
    Ok(Json(json!({ "count": skills.len(), "skills": skills })))
}

async fn get_workflows(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
) -> Result<Json<Value>, Response> {
    authenticate_and_authorize(&state, &headers, RbacAction::ViewResults).await?;
    let cfg = state.load_config();
    let reg = state.load_registry(&cfg);
    let workflows: Vec<_> = reg.workflows.values().cloned().collect();
    Ok(Json(json!({ "count": workflows.len(), "workflows": workflows })))
}

async fn list_tasks(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
) -> Result<Json<Value>, Response> {
    authenticate_and_authorize(&state, &headers, RbacAction::ViewResults).await?;
    let store = TaskStore::new(&state.project_root);
    let tasks = store.list().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response()
    })?;
    Ok(Json(json!({ "count": tasks.len(), "tasks": tasks })))
}

#[derive(Deserialize)]
struct CreateTaskPayload {
    task_id: String,
    title: String,
    objective: String,
    #[serde(default)]
    tier: Option<String>,
    #[serde(default)]
    constraints: Vec<String>,
    #[serde(default)]
    acceptance_criteria: Vec<String>,
}

async fn create_task(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Json(payload): Json<CreateTaskPayload>,
) -> Result<(StatusCode, Json<Value>), Response> {
    let (identity, role) =
        authenticate_and_authorize(&state, &headers, RbacAction::CreateTask).await?;
    let cfg = state.load_config();
    let tier_str = payload.tier.as_deref().unwrap_or("standard");
    let tier = match tier_str {
        "quick" => WorkflowTier::Quick,
        "strict" => WorkflowTier::Strict,
        _ => WorkflowTier::Standard,
    };
    let criteria = if payload.acceptance_criteria.is_empty() {
        vec!["All acceptance criteria verified with automated tests".to_string()]
    } else {
        payload.acceptance_criteria
    };

    let contract = TaskContract {
        task_id: payload.task_id.clone(),
        project_id: cfg.project_name,
        workflow_id: Some(tier.default_workflow_id().to_string()),
        title: payload.title,
        objective: payload.objective,
        pinned_commit_sha: detect_git_head_sha(&state.project_root),
        constraints: payload.constraints,
        acceptance_criteria: criteria,
        verification: vec!["unit_tests".to_string(), "code_review".to_string()],
    };

    let run = TaskRun::new(contract);
    let store = TaskStore::new(&state.project_root);
    store.save(&run).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response()
    })?;
    if let Some(pg) = &state.db {
        pg.upsert_task(&run, tier_str).await.map_err(|e| {
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": format!("PostgreSQL persistence failed: {e}") })),
            )
                .into_response()
        })?;
    }
    state
        .record_audit(
            &identity.subject,
            role_to_str(role),
            "create_task",
            &payload.task_id,
            "allowed",
            "Created task via Axum REST API",
        )
        .await;

    Ok((StatusCode::CREATED, Json(json!({ "task": run }))))
}

async fn get_task(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<Value>, Response> {
    authenticate_and_authorize(&state, &headers, RbacAction::ViewResults).await?;
    let store = TaskStore::new(&state.project_root);
    let task = store.load(&id).map_err(|e| {
        (StatusCode::NOT_FOUND, Json(json!({ "error": e.to_string() }))).into_response()
    })?;
    let evidence = store.load_evidence(&id).unwrap_or(None);
    Ok(Json(json!({ "task": task, "evidence": evidence })))
}

async fn approve_task(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<Value>, Response> {
    let (identity, role) =
        authenticate_and_authorize(&state, &headers, RbacAction::ApproveTask).await?;
    let store = TaskStore::new(&state.project_root);
    let mut run = store.load(&id).map_err(|e| {
        (StatusCode::NOT_FOUND, Json(json!({ "error": e.to_string() }))).into_response()
    })?;
    WorkflowEngine::approve_plan(&mut run);
    store.save(&run).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response()
    })?;
    if let Some(pg) = &state.db {
        pg.upsert_task(&run, "standard").await.map_err(|e| {
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": format!("PostgreSQL persistence failed: {e}") })),
            )
                .into_response()
        })?;
    }
    state
        .record_audit(
            &identity.subject,
            role_to_str(role),
            "approve_task",
            &id,
            "allowed",
            "Plan approved via Axum REST API",
        )
        .await;
    Ok(Json(json!({ "task": run })))
}

async fn cancel_task(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<Value>, Response> {
    let (identity, role) =
        authenticate_and_authorize(&state, &headers, RbacAction::CreateTask).await?;
    let cfg = state.load_config();
    let reg = state.load_registry(&cfg);
    let store = TaskStore::new(&state.project_root);
    let mut run = store.load(&id).map_err(|e| {
        (StatusCode::NOT_FOUND, Json(json!({ "error": e.to_string() }))).into_response()
    })?;
    let wf_id = run
        .contract
        .workflow_id
        .as_deref()
        .unwrap_or("feature-development");
    if let Some(wf) = reg.workflows.get(wf_id) {
        WorkflowEngine::transition(&mut run, TaskState::Cancelled, wf, None).map_err(|e| {
            (StatusCode::BAD_REQUEST, Json(json!({ "error": e.to_string() }))).into_response()
        })?;
    } else {
        run.state = TaskState::Cancelled;
        run.record_event("api", "cancelled", "Cancelled via REST API");
    }
    store.save(&run).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response()
    })?;
    if let Some(pg) = &state.db {
        pg.upsert_task(&run, "standard").await.map_err(|e| {
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": format!("PostgreSQL persistence failed: {e}") })),
            )
                .into_response()
        })?;
    }
    state
        .record_audit(
            &identity.subject,
            role_to_str(role),
            "cancel_task",
            &id,
            "allowed",
            "Task cancelled via Axum REST API",
        )
        .await;
    Ok(Json(json!({ "task": run })))
}

async fn get_task_events(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<Value>, Response> {
    authenticate_and_authorize(&state, &headers, RbacAction::ViewResults).await?;
    let store = TaskStore::new(&state.project_root);
    let task = store.load(&id).map_err(|e| {
        (StatusCode::NOT_FOUND, Json(json!({ "error": e.to_string() }))).into_response()
    })?;
    Ok(Json(json!({
        "task_id": id,
        "state": task.state,
        "history": task.history,
        "events": task.events
    })))
}

async fn get_task_handoff(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<Value>, Response> {
    authenticate_and_authorize(&state, &headers, RbacAction::ViewResults).await?;
    let store = TaskStore::new(&state.project_root);
    let task = store.load(&id).map_err(|e| {
        (StatusCode::NOT_FOUND, Json(json!({ "error": e.to_string() }))).into_response()
    })?;
    let evidence = store.load_evidence(&id).unwrap_or(None);
    let packet = build_handoff_packet(
        &state.project_root,
        &task,
        evidence.as_ref(),
        "claude-code",
        "gemini-cli",
        2000,
    );
    Ok(Json(json!({ "handoff": packet })))
}

#[derive(Deserialize, Default)]
struct EvalPayload {
    #[serde(default)]
    task_id: Option<String>,
}

async fn run_evaluation(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Json(payload): Json<EvalPayload>,
) -> Result<Json<Value>, Response> {
    authenticate_and_authorize(&state, &headers, RbacAction::ViewResults).await?;
    let start = Instant::now();
    let cfg = state.load_config();
    let reg = state.load_registry(&cfg);
    let report =
        EvaluationEngine::evaluate_workspace(&state.project_root, &reg, payload.task_id.as_deref());
    let _ = EvaluationEngine::save_report(&state.project_root, &report);
    if let Some(pg) = &state.db {
        let _ = pg.record_evaluation(&cfg.project_name, &report).await;
    }
    let _ = TelemetryLogger::new(&state.project_root).record_span(
        "ptechstack.api.evaluate",
        "api",
        "ok",
        start.elapsed().as_millis() as u64,
        json!({ "score": report.total_score, "grade": report.grade }),
    );
    Ok(Json(json!({ "evaluation": report })))
}

async fn export_otlp(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
) -> Result<Json<Value>, Response> {
    authenticate_and_authorize(&state, &headers, RbacAction::ViewResults).await?;
    let cfg = state.load_config();
    let otlp = TelemetryLogger::new(&state.project_root).export_otlp_json(&cfg.project_name, 100);
    Ok(Json(otlp))
}

async fn get_marketplace(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
) -> Result<Json<Value>, Response> {
    authenticate_and_authorize(&state, &headers, RbacAction::ViewResults).await?;
    let cfg = state.load_config();
    let installed: Vec<String> = cfg
        .installed_packs
        .iter()
        .map(|p| p.name.clone())
        .collect();
    let index = load_marketplace_index(&state.project_root);
    Ok(Json(json!({
        "schema_version": index.schema_version,
        "updated_at": index.updated_at,
        "count": index.packs.len(),
        "installed": installed,
        "packs": index.packs
    })))
}

async fn list_workers_and_jobs(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
) -> Result<Json<Value>, Response> {
    authenticate_and_authorize(&state, &headers, RbacAction::ViewResults).await?;
    let store = WorkerStore::new(&state.project_root);
    let workers = store.list_workers();
    let jobs = store.list_jobs();
    Ok(Json(json!({
        "workers": workers,
        "jobs": jobs
    })))
}

#[derive(Deserialize)]
struct RegisterWorkerPayload {
    worker_id: String,
    hostname: String,
    #[serde(default)]
    capabilities: Vec<String>,
}

async fn register_worker(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Json(payload): Json<RegisterWorkerPayload>,
) -> Result<Json<Value>, Response> {
    let (identity, role) =
        authenticate_and_authorize(&state, &headers, RbacAction::ExecuteWorkerJob).await?;
    let store = WorkerStore::new(&state.project_root);
    let node = store
        .register_worker(payload.worker_id.clone(), payload.hostname, payload.capabilities)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": e.to_string() })),
            )
                .into_response()
        })?;
    state
        .record_audit(
            &identity.subject,
            role_to_str(role),
            "register_worker",
            &payload.worker_id,
            "allowed",
            "Remote worker node registered",
        )
        .await;
    Ok(Json(json!({ "worker": node })))
}

#[derive(Deserialize)]
struct EnqueueJobPayload {
    task_id: String,
    commands: Vec<String>,
    #[serde(default)]
    idempotency_key: Option<String>,
    #[serde(default)]
    max_attempts: Option<u32>,
}

async fn enqueue_worker_job(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Json(payload): Json<EnqueueJobPayload>,
) -> Result<(StatusCode, Json<Value>), Response> {
    let (identity, role) =
        authenticate_and_authorize(&state, &headers, RbacAction::CreateTask).await?;
    if payload.commands.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "commands array must not be empty" })),
        )
            .into_response());
    }
    let store = WorkerStore::new(&state.project_root);
    let job = store
        .enqueue_job_with_options(
            payload.task_id.clone(),
            payload.commands,
            payload.idempotency_key,
            payload.max_attempts.unwrap_or(3),
        )
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": e.to_string() })),
            )
                .into_response()
        })?;
    state
        .record_audit(
            &identity.subject,
            role_to_str(role),
            "enqueue_worker_job",
            &job.job_id,
            "allowed",
            &format!("Queued remote job for task {}", payload.task_id),
        )
        .await;
    Ok((StatusCode::CREATED, Json(json!({ "job": job }))))
}

#[derive(Deserialize)]
struct ClaimJobPayload {
    worker_id: String,
}

async fn claim_worker_job(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Json(payload): Json<ClaimJobPayload>,
) -> Result<Json<Value>, Response> {
    authenticate_and_authorize(&state, &headers, RbacAction::ExecuteWorkerJob).await?;
    let store = WorkerStore::new(&state.project_root);
    let job = store.claim_next_job(&payload.worker_id).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response()
    })?;
    Ok(Json(json!({ "job": job })))
}

#[derive(Deserialize)]
struct HeartbeatJobPayload {
    worker_id: String,
    fencing_token: u64,
    #[serde(default)]
    extend_seconds: Option<i64>,
}

async fn heartbeat_worker_job(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    AxumPath(job_id): AxumPath<String>,
    Json(payload): Json<HeartbeatJobPayload>,
) -> Result<Json<Value>, Response> {
    authenticate_and_authorize(&state, &headers, RbacAction::ExecuteWorkerJob).await?;
    let store = WorkerStore::new(&state.project_root);
    let result = store
        .heartbeat_job(
            &job_id,
            &payload.worker_id,
            payload.fencing_token,
            payload.extend_seconds.unwrap_or(120),
        )
        .map_err(|e| {
            let code = if e.kind() == std::io::ErrorKind::InvalidInput {
                StatusCode::CONFLICT
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };
            (code, Json(json!({ "error": e.to_string() }))).into_response()
        })?;
    let Some(job) = result else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("Job '{job_id}' not found") })),
        )
            .into_response());
    };
    Ok(Json(json!({ "job": job })))
}

#[derive(Deserialize)]
struct CompleteJobPayload {
    worker_id: String,
    #[serde(default)]
    fencing_token: Option<u64>,
    passed: bool,
    #[serde(default)]
    rejected_by_policy: bool,
    exit_code: i32,
    #[serde(default)]
    duration_ms: u64,
    summary: String,
    #[serde(default)]
    output: String,
}

async fn complete_worker_job(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    AxumPath(job_id): AxumPath<String>,
    Json(payload): Json<CompleteJobPayload>,
) -> Result<Json<Value>, Response> {
    let (identity, role) =
        authenticate_and_authorize(&state, &headers, RbacAction::ExecuteWorkerJob).await?;
    let store = WorkerStore::new(&state.project_root);
    let status = if payload.rejected_by_policy {
        WorkerJobStatus::Rejected
    } else if payload.passed {
        WorkerJobStatus::Succeeded
    } else {
        WorkerJobStatus::Failed
    };

    let Some(job) = store
        .complete_job(
            &job_id,
            &payload.worker_id,
            payload.fencing_token,
            status,
            payload.exit_code,
            payload.summary.clone(),
            payload.output.clone(),
        )
        .map_err(|e| {
            let code = if e.kind() == std::io::ErrorKind::InvalidInput {
                StatusCode::CONFLICT
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };
            (code, Json(json!({ "error": e.to_string() }))).into_response()
        })?
    else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("Job '{job_id}' not found") })),
        )
            .into_response());
    };

    // Persist an objective EvidenceReport for the associated task.
    let evidence = EvidenceReport {
        task_id: job.task_id.clone(),
        generated_at: Utc::now(),
        tests_passed: payload.passed && !payload.rejected_by_policy,
        lint_passed: payload.passed && !payload.rejected_by_policy,
        review_verdict: None,
        checks: vec![CheckResult {
            name: format!("remote_worker:{}", payload.worker_id),
            command: job.commands.join(" && "),
            exit_code: payload.exit_code,
            passed: payload.passed,
            duration_ms: payload.duration_ms,
            output_excerpt: payload.output.chars().take(1000).collect(),
        }],
        notes: vec![payload.summary.clone()],
    };
    let ev_dir = state.project_root.join(".ptechstack").join("evidence");
    let _ = fs::create_dir_all(&ev_dir);
    if let Ok(ev_json) = serde_json::to_string_pretty(&evidence) {
        let _ = fs::write(ev_dir.join(format!("{}.json", job.task_id)), ev_json);
    }

    let _ = TelemetryLogger::new(&state.project_root).record_span(
        "ptechstack.worker.job",
        &payload.worker_id,
        if payload.passed { "ok" } else { "error" },
        payload.duration_ms,
        json!({ "job_id": job.job_id, "task_id": job.task_id, "exit_code": payload.exit_code }),
    );
    state
        .record_audit(
            &identity.subject,
            role_to_str(role),
            "complete_worker_job",
            &job.job_id,
            if payload.passed { "succeeded" } else { "failed" },
            &payload.summary,
        )
        .await;

    Ok(Json(json!({ "job": job, "evidence_recorded": true })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::{parse_role_map, sign_test_hs256_jwt, DeploymentMode};
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tempfile::tempdir;
    use tower::ServiceExt;

    #[tokio::test]
    async fn enforces_rbac_and_serves_full_api_lifecycle() {
        let tmp = tempdir().unwrap();
        let state = Arc::new(ApiState::new(tmp.path().to_path_buf(), None));
        let app = build_router(state);

        // 1. Health
        let res = app
            .clone()
            .oneshot(Request::builder().uri("/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        // 2. Create task as developer -> 201
        let create_req = Request::builder()
            .method("POST")
            .uri("/api/tasks")
            .header("content-type", "application/json")
            .header("x-ptechstack-role", "developer")
            .body(Body::from(
                r#"{"task_id":"TASK-API-1","title":"API test","objective":"Verify Axum RBAC","tier":"quick"}"#,
            ))
            .unwrap();
        let res = app.clone().oneshot(create_req).await.unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);

        // 3. Approve as viewer -> 403 Forbidden
        let deny_req = Request::builder()
            .method("POST")
            .uri("/api/tasks/TASK-API-1/approve")
            .header("x-ptechstack-role", "viewer")
            .body(Body::empty())
            .unwrap();
        let res = app.clone().oneshot(deny_req).await.unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);

        // 4. Approve as reviewer -> 200 OK
        let approve_req = Request::builder()
            .method("POST")
            .uri("/api/tasks/TASK-API-1/approve")
            .header("x-ptechstack-role", "reviewer")
            .body(Body::empty())
            .unwrap();
        let res = app.clone().oneshot(approve_req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        // 5. Run evaluation & export OTLP traces -> 200 OK with resourceSpans
        let eval_req = Request::builder()
            .method("POST")
            .uri("/api/evaluations")
            .header("content-type", "application/json")
            .body(Body::from("{}"))
            .unwrap();
        let res = app.clone().oneshot(eval_req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let otlp_req = Request::builder()
            .uri("/api/telemetry/otlp")
            .body(Body::empty())
            .unwrap();
        let res = app.oneshot(otlp_req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let val: Value = serde_json::from_slice(&bytes).unwrap();
        assert!(val["resourceSpans"].is_array());
    }

    #[tokio::test]
    async fn authenticates_oidc_jwt_and_enforces_sso_org_role_mapping() {
        let tmp = tempdir().unwrap();
        let secret = "v08-oidc-test-secret";
        let auth = AuthConfig {
            oidc_issuer: Some("https://sso.ptechstack.dev".to_string()),
            oidc_audience: Some("ptechstack-team".to_string()),
            oidc_hmac_secret: Some(secret.to_string()),
            github_client_id: Some("gh-client-demo".to_string()),
            sso_role_map: parse_role_map("team-reviewers=reviewer,team-devs=developer"),
            ..Default::default()
        };
        let state = Arc::new(ApiState::with_config(tmp.path().to_path_buf(), auth, None));
        let app = build_router(state);

        // 1. Auth providers endpoint exposes OIDC & GitHub OAuth URL
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/auth/providers")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let providers: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(providers["oidc"]["enabled"], true);
        assert_eq!(providers["github_oauth"]["enabled"], true);

        // 2. Unauthenticated request is rejected with 401
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/auth/whoami")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        // 3. Valid OIDC JWT resolves identity & Reviewer role via /api/auth/whoami
        let token = sign_test_hs256_jwt(
            &json!({
                "sub": "gh|trannhatphi",
                "email": "phi@example.com",
                "iss": "https://sso.ptechstack.dev",
                "aud": "ptechstack-team",
                "exp": Utc::now().timestamp() + 600,
                "groups": ["team-reviewers"]
            }),
            secret,
        );
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/api/auth/whoami")
                    .header("authorization", format!("Bearer {token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let me: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(me["identity"]["subject"], "gh|trannhatphi");
        assert_eq!(me["identity"]["role"], "reviewer");
    }

    #[tokio::test]
    async fn production_mode_ignores_client_role_header_escalation() {
        let tmp = tempdir().unwrap();
        let auth = AuthConfig {
            deployment_mode: DeploymentMode::Production,
            api_token: Some("prod-dev-token".to_string()),
            api_token_role: Some(WorkspaceRole::Developer),
            ..Default::default()
        };
        let state = Arc::new(ApiState::with_config(tmp.path().to_path_buf(), auth, None));
        let app = build_router(state);

        // Client attempts to spoof `X-Ptechstack-Role: owner` with a developer bearer token
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/api/auth/whoami")
                    .header("authorization", "Bearer prod-dev-token")
                    .header("x-ptechstack-role", "owner")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let me: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(me["identity"]["role"], "developer");
    }

    #[tokio::test]
    async fn worker_token_is_isolated_from_task_approval_and_api_token_ignores_owner_header() {
        let tmp = tempdir().unwrap();
        let auth = AuthConfig {
            api_token: Some("dev-api-token".to_string()),
            worker_token: Some("isolated-worker-token".to_string()),
            ..Default::default()
        };
        let state = Arc::new(ApiState::with_config(tmp.path().to_path_buf(), auth, None));
        let app = build_router(state);

        // 1. Even in Development mode, API token MUST ignore client `X-Ptechstack-Role: owner`
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/auth/whoami")
                    .header("authorization", "Bearer dev-api-token")
                    .header("x-ptechstack-role", "owner")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let me: Value = serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
        assert_eq!(me["identity"]["role"], "developer");

        // 2. Worker token can claim worker jobs (200 OK), but is FORBIDDEN from creating tasks (403)
        let claim_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/workers/claim")
                    .header("authorization", "Bearer isolated-worker-token")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"worker_id":"w1"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(claim_res.status(), StatusCode::OK);

        let create_res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/tasks")
                    .header("authorization", "Bearer isolated-worker-token")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"task_id":"T-BAD","title":"x","objective":"y"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(create_res.status(), StatusCode::FORBIDDEN);
    }
}
