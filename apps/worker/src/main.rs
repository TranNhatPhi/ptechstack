use ptechstack_worker::{
    validate_api_transport, WorkerConfig, WorkerRunner, DEFAULT_COMMAND_TIMEOUT_SECS,
};
use std::env;
use std::path::PathBuf;

#[tokio::main]
async fn main() {
    let api_url =
        env::var("PTECHSTACK_API_URL").unwrap_or_else(|_| "http://127.0.0.1:8080".to_string());
    // Prefer dedicated isolated worker credential (`PTECHSTACK_WORKER_TOKEN`), falling back to API token.
    let api_token = env::var("PTECHSTACK_WORKER_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty())
        .or_else(|| {
            env::var("PTECHSTACK_API_TOKEN")
                .ok()
                .filter(|t| !t.trim().is_empty())
        });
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
    let command_timeout_secs: u64 = env::var("PTECHSTACK_JOB_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_COMMAND_TIMEOUT_SECS);
    let allow_insecure_http = env::var("PTECHSTACK_ALLOW_INSECURE_HTTP")
        .ok()
        .is_some_and(|v| v.eq_ignore_ascii_case("true") || v == "1");
    let run_once = env::args().any(|a| a == "--once");

    if let Err(err) = validate_api_transport(&api_url, allow_insecure_http) {
        eprintln!("FATAL: {err}");
        std::process::exit(1);
    }

    let runner = WorkerRunner::new(WorkerConfig {
        api_url: api_url.clone(),
        api_token,
        worker_id: worker_id.clone(),
        hostname,
        workspace_root: workspace_root.clone(),
        poll_interval_ms,
        command_timeout_secs,
        allow_insecure_http,
    });

    println!(
        "Ptechstack Remote Worker v{} (id={}, api={}, root={}, timeout={}s)",
        env!("CARGO_PKG_VERSION"),
        worker_id,
        api_url,
        workspace_root.display(),
        command_timeout_secs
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
