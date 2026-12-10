use ptechstack_worker::{WorkerConfig, WorkerRunner};
use std::env;
use std::path::PathBuf;

#[tokio::main]
async fn main() {
    let api_url =
        env::var("PTECHSTACK_API_URL").unwrap_or_else(|_| "http://127.0.0.1:8080".to_string());
    let api_token = env::var("PTECHSTACK_API_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty());
    let worker_id = env::var("PTECHSTACK_WORKER_ID").unwrap_or_else(|_| "worker-local-1".to_string());
    let hostname = env::var("HOSTNAME")
        .or_else(|_| env::var("COMPUTERNAME"))
        .unwrap_or_else(|_| "localhost".to_string());
    let workspace_root = env::var("PTECHSTACK_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    let poll_interval_ms: u64 = env::var("PTECHSTACK_POLL_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2000);
    let run_once = env::args().any(|a| a == "--once");

    let runner = WorkerRunner::new(WorkerConfig {
        api_url: api_url.clone(),
        api_token,
        worker_id: worker_id.clone(),
        hostname,
        workspace_root: workspace_root.clone(),
        poll_interval_ms,
    });

    println!(
        "Ptechstack Remote Worker v{} (id={}, api={}, root={})",
        env!("CARGO_PKG_VERSION"),
        worker_id,
        api_url,
        workspace_root.display()
    );

    if run_once {
        if let Err(err) = runner.register().await {
            eprintln!("Registration error: {err}");
            std::process::exit(1);
        }
        match runner.poll_and_execute_once().await {
            Ok(processed) => println!("Worker --once completed (processed={processed})."),
            Err(err) => {
                eprintln!("Worker execution error: {err}");
                std::process::exit(1);
            }
        }
    } else if let Err(err) = runner.run_loop().await {
        eprintln!("Worker loop terminated: {err}");
        std::process::exit(1);
    }
}
