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
    let api_token = env::var("PTECHSTACK_API_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty());

    let state = Arc::new(ApiState::new(project_root.clone(), api_token));
    let app = build_router(state);

    let addr: SocketAddr = format!("{host}:{port}")
        .parse()
        .expect("Valid PTECHSTACK_API_HOST:PTECHSTACK_API_PORT");
    let listener = TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");

    println!(
        "Ptechstack Axum API v{} listening on http://{} (root={})",
        env!("CARGO_PKG_VERSION"),
        addr,
        project_root.display()
    );
    axum::serve(listener, app).await.expect("Axum server error");
}
