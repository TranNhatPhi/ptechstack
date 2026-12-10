use ptechstack_api::auth::AuthConfig;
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
                eprintln!("Warning: {err} — falling back to local file storage.");
                None
            }
        },
        None => None,
    };

    let storage_mode = if db.is_some() {
        "postgres+local"
    } else {
        "local"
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
        "Ptechstack Axum API v{} listening on http://{} (root={}, storage={}, auth=[{}])",
        env!("CARGO_PKG_VERSION"),
        addr,
        project_root.display(),
        storage_mode,
        auth_modes
    );
    axum::serve(listener, app).await.expect("Axum server error");
}
