use ptechstack_core::{PolicyDefinition, PolicyRules};
use ptechstack_policy::{parse_command_tokens, ActionKind, ExecutionContext, PolicyEngine};
use ptechstack_registry::Registry;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::process::Command;

#[derive(Debug, Clone)]
pub struct WorkerConfig {
    pub api_url: String,
    pub api_token: Option<String>,
    pub worker_id: String,
    pub hostname: String,
    pub workspace_root: PathBuf,
    pub poll_interval_ms: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ClaimedJob {
    pub job_id: String,
    pub task_id: String,
    pub commands: Vec<String>,
    #[serde(default)]
    pub fencing_token: u64,
}

pub struct WorkerRunner {
    config: WorkerConfig,
}

impl WorkerRunner {
    pub fn new(config: WorkerConfig) -> Self {
        Self { config }
    }

    pub async fn register(&self) -> Result<(), String> {
        let payload = json!({
            "worker_id": self.config.worker_id,
            "hostname": self.config.hostname,
            "capabilities": ["verify", "policy_enforced_shell", std::env::consts::OS]
        });
        let (status, _) = http_post_json(
            &self.config.api_url,
            "/api/workers/register",
            self.config.api_token.as_deref(),
            &payload,
        )
        .await?;
        if status >= 400 {
            return Err(format!("Worker registration failed with HTTP {status}"));
        }
        Ok(())
    }

    /// Claims and executes at most one queued job from `ptechstack-api`.
    /// Returns `Ok(true)` if a job was processed, or `Ok(false)` when the queue is empty.
    pub async fn poll_and_execute_once(&self) -> Result<bool, String> {
        let (status, body) = http_post_json(
            &self.config.api_url,
            "/api/workers/claim",
            self.config.api_token.as_deref(),
            &json!({ "worker_id": self.config.worker_id }),
        )
        .await?;

        if status >= 400 {
            return Err(format!("Claim request failed with HTTP {status}: {body}"));
        }

        let job_val = body.get("job").cloned().unwrap_or(Value::Null);
        if job_val.is_null() {
            return Ok(false);
        }
        let job: ClaimedJob = serde_json::from_value(job_val)
            .map_err(|e| format!("Malformed claimed job payload: {e}"))?;

        let start = Instant::now();
        let engine = build_policy_engine(&self.config.workspace_root);
        let exec_ctx = ExecutionContext {
            role: "developer".to_string(),
            read_only: false,
        };

        // Hard Policy Gate: verify EVERY command before spawning a subprocess (anchored to workspace_root).
        for cmd in &job.commands {
            if let Err(violation) = engine.evaluate_in_workspace(
                &self.config.workspace_root,
                &exec_ctx,
                &ActionKind::RunCommand {
                    command: cmd.clone(),
                },
            ) {
                let complete_payload = json!({
                    "worker_id": self.config.worker_id,
                    "fencing_token": job.fencing_token,
                    "passed": false,
                    "rejected_by_policy": true,
                    "exit_code": 126,
                    "duration_ms": start.elapsed().as_millis() as u64,
                    "summary": format!("Blocked by PolicyEngine: {violation}"),
                    "output": violation.to_string()
                });
                let _ = http_post_json(
                    &self.config.api_url,
                    &format!("/api/workers/jobs/{}/complete", job.job_id),
                    self.config.api_token.as_deref(),
                    &complete_payload,
                )
                .await?;
                return Ok(true);
            }
        }

        // Execute verified commands sequentially inside workspace_root.
        let mut combined_output = String::new();
        let mut all_passed = true;
        let mut last_code = 0i32;

        for cmd in &job.commands {
            let output = run_shell_command(&self.config.workspace_root, cmd).await;
            match output {
                Ok((code, text)) => {
                    last_code = code;
                    combined_output.push_str(&format!("$ {cmd}\n{text}\n"));
                    if code != 0 {
                        all_passed = false;
                        break;
                    }
                }
                Err(err) => {
                    last_code = 1;
                    all_passed = false;
                    combined_output.push_str(&format!("$ {cmd}\nERROR: {err}\n"));
                    break;
                }
            }
        }

        let summary = if all_passed {
            format!(
                "Executed {} command(s) cleanly on worker '{}'",
                job.commands.len(),
                self.config.worker_id
            )
        } else {
            format!(
                "Execution failed (exit_code={last_code}) on worker '{}'",
                self.config.worker_id
            )
        };

        let complete_payload = json!({
            "worker_id": self.config.worker_id,
            "fencing_token": job.fencing_token,
            "passed": all_passed,
            "rejected_by_policy": false,
            "exit_code": last_code,
            "duration_ms": start.elapsed().as_millis() as u64,
            "summary": summary,
            "output": combined_output
        });

        let (c_status, _) = http_post_json(
            &self.config.api_url,
            &format!("/api/workers/jobs/{}/complete", job.job_id),
            self.config.api_token.as_deref(),
            &complete_payload,
        )
        .await?;
        if c_status >= 400 {
            return Err(format!("Complete request failed with HTTP {c_status}"));
        }

        Ok(true)
    }

    pub async fn run_loop(&self) -> Result<(), String> {
        self.register().await?;
        let interval = Duration::from_millis(self.config.poll_interval_ms.max(250));
        loop {
            match self.poll_and_execute_once().await {
                Ok(true) => {
                    println!(
                        "[worker:{}] Processed a remote job.",
                        self.config.worker_id
                    );
                }
                Ok(false) => {
                    tokio::time::sleep(interval).await;
                }
                Err(err) => {
                    eprintln!("[worker:{}] Poll error: {err}", self.config.worker_id);
                    tokio::time::sleep(interval).await;
                }
            }
        }
    }
}

fn build_policy_engine(workspace_root: &Path) -> PolicyEngine {
    let mut policies = vec![PolicyDefinition {
        id: "worker-baseline-safety".to_string(),
        version: "1.0.0".to_string(),
        description: Some("Hard baseline guardrails enforced on every remote worker".to_string()),
        rules: PolicyRules::default(),
        protected_paths: vec![".env".to_string(), ".env.*".to_string(), "**/*.pem".to_string()],
        denied_command_patterns: vec![
            "DROP DATABASE".to_string(),
            "git push --force".to_string(),
            "rm -rf /".to_string(),
        ],
    }];

    for candidate in [
        workspace_root.join(".ptechstack").join("registry"),
        workspace_root.join("registry"),
    ] {
        if candidate.is_dir() {
            if let Ok(reg) = Registry::load_from_dir(&candidate) {
                policies.extend(reg.policies.into_values());
            }
        }
    }

    PolicyEngine::new(policies).with_command_allowlist([
        "cargo",
        "npm",
        "npx",
        "node",
        "pytest",
        "python",
        "python3",
        "go",
        "git",
        "ptechstack",
        "echo",
    ])
}

/// Executes a pre-validated command WITHOUT invoking a shell (`sh -c` / `cmd /C`),
/// preventing shell metacharacter injection across Linux, macOS, and Windows.
async fn run_shell_command(cwd: &Path, command: &str) -> Result<(i32, String), String> {
    let tokens = parse_command_tokens(command)?;
    let (exe, args) = tokens
        .split_first()
        .ok_or_else(|| "Empty command".to_string())?;

    if exe.eq_ignore_ascii_case("echo") {
        return Ok((0, args.join(" ")));
    }

    let output = Command::new(exe)
        .args(args)
        .current_dir(cwd)
        .output()
        .await
        .map_err(|e| format!("Failed to spawn executable '{exe}': {e}"))?;

    let code = output.status.code().unwrap_or(1);
    let mut text = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stderr.is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&stderr);
    }
    Ok((code, text.trim().to_string()))
}

pub async fn http_post_json(
    base_url: &str,
    path: &str,
    token: Option<&str>,
    payload: &Value,
) -> Result<(u16, Value), String> {
    let stripped = base_url
        .trim_end_matches('/')
        .strip_prefix("http://")
        .ok_or_else(|| {
            format!("Unsupported PTECHSTACK_API_URL '{base_url}' (expected http://host:port)")
        })?;
    let host_port = stripped.split('/').next().unwrap_or(stripped);
    let mut stream = TcpStream::connect(host_port)
        .await
        .map_err(|e| format!("Failed to connect to {host_port}: {e}"))?;

    let body = payload.to_string();
    let mut req = format!(
        "POST {path} HTTP/1.1\r\nHost: {host_port}\r\nContent-Type: application/json\r\nX-Ptechstack-Role: developer\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    if let Some(tok) = token {
        req.push_str(&format!("Authorization: Bearer {tok}\r\n"));
    }
    req.push_str("\r\n");
    req.push_str(&body);

    stream
        .write_all(req.as_bytes())
        .await
        .map_err(|e| format!("Failed to write HTTP request: {e}"))?;

    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .await
        .map_err(|e| format!("Failed to read HTTP response: {e}"))?;

    let response_str = String::from_utf8_lossy(&raw);
    let (head, body_part) = response_str
        .split_once("\r\n\r\n")
        .ok_or_else(|| "Invalid HTTP response from API server".to_string())?;

    let status_code = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .unwrap_or(500);

    let decoded_body = if head.to_lowercase().contains("transfer-encoding: chunked") {
        decode_chunked(body_part)
    } else {
        body_part.to_string()
    };

    let json_val = serde_json::from_str::<Value>(decoded_body.trim())
        .unwrap_or_else(|_| json!({ "raw": decoded_body.trim() }));
    Ok((status_code, json_val))
}

fn decode_chunked(raw: &str) -> String {
    let mut out = String::new();
    let mut rest = raw;
    while let Some((size_hex, after)) = rest.split_once("\r\n") {
        let Ok(len) = usize::from_str_radix(size_hex.trim(), 16) else {
            break;
        };
        if len == 0 || after.len() < len {
            break;
        }
        out.push_str(&after[..len]);
        rest = after[len..].strip_prefix("\r\n").unwrap_or(&after[len..]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use ptechstack_api::{build_router, ApiState};
    use std::sync::Arc;
    use tempfile::tempdir;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn worker_claims_executes_safe_job_and_blocks_policy_violation() {
        let tmp = tempdir().unwrap();
        let state = Arc::new(ApiState::new(tmp.path().to_path_buf(), None));
        let app = build_router(state);

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server_handle = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let api_url = format!("http://{addr}");
        let runner = WorkerRunner::new(WorkerConfig {
            api_url: api_url.clone(),
            api_token: None,
            worker_id: "worker-test-1".to_string(),
            hostname: "ci-runner".to_string(),
            workspace_root: tmp.path().to_path_buf(),
            poll_interval_ms: 250,
        });
        runner.register().await.unwrap();

        // 1. Enqueue safe verification job -> should succeed & write EvidenceReport
        let (st, _) = http_post_json(
            &api_url,
            "/api/workers/jobs",
            None,
            &json!({ "task_id": "TASK-W1", "commands": ["echo ptechstack-worker-ok"] }),
        )
        .await
        .unwrap();
        assert_eq!(st, 201);
        assert!(runner.poll_and_execute_once().await.unwrap());

        let ev_path = tmp
            .path()
            .join(".ptechstack")
            .join("evidence")
            .join("TASK-W1.json");
        assert!(ev_path.is_file());
        let ev_raw = std::fs::read_to_string(ev_path).unwrap();
        let ev_json: Value = serde_json::from_str(&ev_raw).unwrap();
        assert_eq!(ev_json["tests_passed"], true);

        // 2. Enqueue dangerous command -> PolicyEngine must reject before execution!
        let (st2, job2_resp) = http_post_json(
            &api_url,
            "/api/workers/jobs",
            None,
            &json!({ "task_id": "TASK-W2", "commands": ["psql -c 'DROP DATABASE prod'"] }),
        )
        .await
        .unwrap();
        assert_eq!(st2, 201);
        let job2_id = job2_resp["job"]["job_id"].as_str().unwrap().to_string();
        assert!(runner.poll_and_execute_once().await.unwrap());

        let job2_file = tmp
            .path()
            .join(".ptechstack")
            .join("workers")
            .join("jobs")
            .join(format!("{job2_id}.json"));
        let job2_state: Value =
            serde_json::from_str(&std::fs::read_to_string(job2_file).unwrap()).unwrap();
        assert_eq!(job2_state["status"], "rejected");
        assert_eq!(job2_state["exit_code"], 126);

        server_handle.abort();
    }
}
