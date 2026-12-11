use ptechstack_api::auth::{AuthConfig, DeploymentMode};
use ptechstack_api::db::PostgresRepo;
use ptechstack_api::{build_router, ApiState};
use std::env;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let project_root = env::var("PTECHSTACK_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    let host = env::var("PTECHSTACK_API_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port: u16 = env::var("PTECHSTACK_API_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8080);

    let auth = AuthConfig::from_env();
    // P0 Fix: Refuse to boot in Production without valid authentication configured.
    if let Err(err) = auth.validate_for_startup() {
        eprintln!("FATAL: {err}");
        std::process::exit(1);
    }

    let explicit_storage_mode = env::var("PTECHSTACK_STORAGE_MODE")
        .ok()
        .map(|s| s.trim().to_lowercase());
    let require_postgres = matches!(explicit_storage_mode.as_deref(), Some("team" | "postgres"))
        || auth.deployment_mode == DeploymentMode::Production;

    let db = match env::var("DATABASE_URL")
        .ok()
        .filter(|u| !u.trim().is_empty())
    {
        Some(url) => match PostgresRepo::connect(&url).await {
            Ok(repo) => {
                println!("Connected to PostgreSQL backend.");
                Some(Arc::new(repo))
            }
            Err(err) => {
                // P1 Fix: Never silently fall back to local files in Team/Production mode (prevents split-brain).
                if require_postgres {
                    eprintln!(
                        "FATAL: PostgreSQL is required in team/production mode, refusing silent local fallback: {err}"
                    );
                    std::process::exit(1);
                }
                eprintln!("Warning (local dev mode): {err} — using local file storage.");
                None
            }
        },
        None => {
            if matches!(explicit_storage_mode.as_deref(), Some("team" | "postgres")) {
                eprintln!(
                    "FATAL: PTECHSTACK_STORAGE_MODE=team requires DATABASE_URL to be configured."
                );
                std::process::exit(1);
            }
            None
        }
    };

    let storage_mode = if db.is_some() {
        "team(postgres)"
    } else {
        "local(file)"
    };
    let auth_modes = auth.active_modes().join(", ");

    let state = Arc::new(ApiState::with_config(project_root.clone(), auth, db));
    let app = build_router(state);

    let addr: SocketAddr = format!("{host}:{port}")
        .parse()
        .expect("Valid PTECHSTACK_API_HOST:PTECHSTACK_API_PORT");
    let listener = TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");

    println!(
        "Ptechstack Axum API v{} listening on http://{} (mode={}, root={}, storage={}, auth=[{}])",
        env!("CARGO_PKG_VERSION"),
        addr,
        auth_deployment_label(require_postgres),
        project_root.display(),
        storage_mode,
        auth_modes
    );
    axum::serve(listener, app).await.expect("Axum server error");
}

fn auth_deployment_label(is_prod: bool) -> &'static str {
    if is_prod {
        "production"
    } else {
        "development"
    }
}
