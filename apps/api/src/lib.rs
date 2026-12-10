use axum::extract::{Path as AxumPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use ptechstack_core::{ProjectConfig, TaskContract, TaskRun, TaskState, WorkflowTier};
use ptechstack_eval::EvaluationEngine;
use ptechstack_policy::{RbacAction, RbacEnforcer, WorkspaceRole};
use ptechstack_registry::Registry;
use ptechstack_workflow::{TaskStore, TelemetryLogger, WorkflowEngine};
use serde::Deserialize;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone)]
pub struct ApiState {
    pub project_root: PathBuf,
    pub api_token: Option<String>,
}

impl ApiState {
    pub fn new(project_root: PathBuf, api_token: Option<String>) -> Self {
        Self {
            project_root,
            api_token,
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
}

pub fn build_router(state: Arc<ApiState>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/projects", get(get_projects))
        .route("/api/skills", get(get_skills))
        .route("/api/workflows", get(get_workflows))
        .route("/api/tasks", get(list_tasks).post(create_task))
        .route("/api/tasks/{id}", get(get_task))
        .route("/api/tasks/{id}/approve", post(approve_task))
        .route("/api/tasks/{id}/cancel", post(cancel_task))
        .route("/api/tasks/{id}/events", get(get_task_events))
        .route("/api/evaluations", post(run_evaluation))
        .route("/api/telemetry/otlp", get(export_otlp))
        .with_state(state)
}

fn check_auth_and_rbac(
    state: &ApiState,
    headers: &HeaderMap,
    action: RbacAction,
) -> Result<WorkspaceRole, Response> {
    if let Some(expected) = &state.api_token {
        let auth = headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if auth != format!("Bearer {expected}") {
            return Err((
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error": "Unauthorized: invalid or missing Bearer token" })),
            )
                .into_response());
        }
    }

    let role_hdr = headers
        .get("x-ptechstack-role")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("developer")
        .to_lowercase();

    let role = match role_hdr.as_str() {
        "owner" => WorkspaceRole::Owner,
        "admin" => WorkspaceRole::Admin,
        "developer" => WorkspaceRole::Developer,
        "reviewer" => WorkspaceRole::Reviewer,
        "viewer" => WorkspaceRole::Viewer,
        other => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": format!("Invalid X-Ptechstack-Role '{other}'") })),
            )
                .into_response());
        }
    };

    if let Err(err) = RbacEnforcer::check(role, action) {
        let _ = TelemetryLogger::new(&state.project_root).record_audit(
            "api",
            role_hdr,
            format!("{action:?}"),
            "api",
            "denied",
            err.to_string(),
        );
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({ "error": err.to_string() })),
        )
            .into_response());
    }

    Ok(role)
}

async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "ptechstack-api",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

async fn get_projects(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
) -> Result<Json<Value>, Response> {
    check_auth_and_rbac(&state, &headers, RbacAction::ViewResults)?;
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
    check_auth_and_rbac(&state, &headers, RbacAction::ViewResults)?;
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
    check_auth_and_rbac(&state, &headers, RbacAction::ViewResults)?;
    let cfg = state.load_config();
    let reg = state.load_registry(&cfg);
    let workflows: Vec<_> = reg.workflows.values().cloned().collect();
    Ok(Json(json!({ "count": workflows.len(), "workflows": workflows })))
}

async fn list_tasks(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
) -> Result<Json<Value>, Response> {
    check_auth_and_rbac(&state, &headers, RbacAction::ViewResults)?;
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
    let role = check_auth_and_rbac(&state, &headers, RbacAction::CreateTask)?;
    let cfg = state.load_config();
    let tier = match payload.tier.as_deref().unwrap_or("standard") {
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
    let _ = TelemetryLogger::new(&state.project_root).record_audit(
        "api",
        format!("{role:?}").to_lowercase(),
        "create_task",
        &payload.task_id,
        "allowed",
        "Created task via Axum REST API",
    );

    Ok((StatusCode::CREATED, Json(json!({ "task": run }))))
}

async fn get_task(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<Value>, Response> {
    check_auth_and_rbac(&state, &headers, RbacAction::ViewResults)?;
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
    let role = check_auth_and_rbac(&state, &headers, RbacAction::ApproveTask)?;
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
    let _ = TelemetryLogger::new(&state.project_root).record_audit(
        "api",
        format!("{role:?}").to_lowercase(),
        "approve_task",
        &id,
        "allowed",
        "Plan approved via Axum REST API",
    );
    Ok(Json(json!({ "task": run })))
}

async fn cancel_task(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<Value>, Response> {
    let role = check_auth_and_rbac(&state, &headers, RbacAction::CreateTask)?;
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
    let _ = TelemetryLogger::new(&state.project_root).record_audit(
        "api",
        format!("{role:?}").to_lowercase(),
        "cancel_task",
        &id,
        "allowed",
        "Task cancelled via Axum REST API",
    );
    Ok(Json(json!({ "task": run })))
}

async fn get_task_events(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<Value>, Response> {
    check_auth_and_rbac(&state, &headers, RbacAction::ViewResults)?;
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
    check_auth_and_rbac(&state, &headers, RbacAction::ViewResults)?;
    let start = Instant::now();
    let cfg = state.load_config();
    let reg = state.load_registry(&cfg);
    let report =
        EvaluationEngine::evaluate_workspace(&state.project_root, &reg, payload.task_id.as_deref());
    let _ = EvaluationEngine::save_report(&state.project_root, &report);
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
    check_auth_and_rbac(&state, &headers, RbacAction::ViewResults)?;
    let cfg = state.load_config();
    let otlp = TelemetryLogger::new(&state.project_root).export_otlp_json(&cfg.project_name, 100);
    Ok(Json(otlp))
}

#[cfg(test)]
mod tests {
    use super::*;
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
}
