use ptechstack_core::{PolicyDefinition, PolicyRules};
use ptechstack_policy::{parse_command_tokens, ActionKind, ExecutionContext, PolicyEngine};
use ptechstack_registry::Registry;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::process::Command;

pub const DEFAULT_COMMAND_TIMEOUT_SECS: u64 = 300;
pub const MAX_OUTPUT_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone)]
pub struct WorkerConfig {
    pub api_url: String,
    pub api_token: Option<String>,
    pub worker_id: String,
    pub hostname: String,
    pub workspace_root: PathBuf,
    pub poll_interval_ms: u64,
    /// Per-command execution timeout in seconds (prevents hung worker jobs).
    pub command_timeout_secs: u64,
    /// Must remain false in production: remote non-localhost URLs require HTTPS TLS.
    pub allow_insecure_http: bool,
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

/// Enforces TLS (`https://`) for all remote API URLs; permits plaintext `http://` only for loopback
/// (`127.0.0.1`, `localhost`, `[::1]`) or when `allow_insecure_http` is explicitly opted in.
pub fn validate_api_transport(api_url: &str, allow_insecure_http: bool) -> Result<(), String> {
    let trimmed = api_url.trim();
    if trimmed.starts_with("https://") {
        return Ok(());
    }
    if let Some(rest) = trimmed.strip_prefix("http://") {
        let host_port = rest.split('/').next().unwrap_or("");
        let host = if host_port.starts_with('[') {
            host_port
                .split(']')
                .next()
                .map(|s| format!("{s}]"))
                .unwrap_or_default()
        } else {
            host_port.split(':').next().unwrap_or("").to_string()
        };
        let is_loopback = matches!(host.as_str(), "localhost" | "127.0.0.1" | "[::1]");
        if is_loopback || allow_insecure_http {
            return Ok(());
        }
        return Err(format!(
            "Refusing to send Bearer credentials over plaintext HTTP to remote host '{host}'. Use https:// or set PTECHSTACK_ALLOW_INSECURE_HTTP=true for isolated testing."
        ));
    }
    Err(format!(
        "Unsupported PTECHSTACK_API_URL '{trimmed}' (expected https://... or local http://127.0.0.1:...)"
    ))
}

/// Truncates job output to `MAX_OUTPUT_BYTES` and redacts common secret/token formats before persisting.
pub fn truncate_and_redact_output(raw: &str, max_bytes: usize) -> String {
    let mut sanitized = String::with_capacity(raw.len().min(max_bytes + 64));
    for word_line in raw.split_inclusive('\n') {
        let redacted_line = redact_secrets_in_line(word_line);
        if sanitized.len() + redacted_line.len() > max_bytes {
            let remaining = max_bytes.saturating_sub(sanitized.len());
            let clipped: String = redacted_line.chars().take(remaining).collect();
            sanitized.push_str(&clipped);
            sanitized.push_str("\n... [output truncated to safety limit]");
            return sanitized;
        }
        sanitized.push_str(&redacted_line);
    }
    sanitized
}

fn redact_secrets_in_line(line: &str) -> String {
    let mut tokens: Vec<String> = Vec::new();
    let mut prev_bearer = false;
    for part in line.split(' ') {
        let trimmed = part.trim();
        let has_newline = part.ends_with('\n');
        let suffix = if has_newline { "\n" } else { "" };

        if prev_bearer && !trimmed.is_empty() {
            tokens.push(format!("[REDACTED]{suffix}"));
            prev_bearer = false;
            continue;
        }
        prev_bearer = trimmed.eq_ignore_ascii_case("bearer");

        let lower = trimmed.to_lowercase();
        let looks_secret = trimmed.starts_with("ghp_")
            || trimmed.starts_with("github_pat_")
            || trimmed.starts_with("sk-")
            || trimmed.starts_with("AKIA")
            || (lower.contains("token=") && trimmed.len() > 12)
            || (lower.contains("secret=") && trimmed.len() > 12)
            || (lower.contains("password=") && trimmed.len() > 12);

        if looks_secret {
            tokens.push(format!("[REDACTED]{suffix}"));
        } else {
            tokens.push(part.to_string());
        }
    }
    tokens.join(" ")
}

impl WorkerRunner {
    pub fn new(config: WorkerConfig) -> Self {
        Self { config }
    }

    pub async fn register(&self) -> Result<(), String> {
        validate_api_transport(&self.config.api_url, self.config.allow_insecure_http)?;
        let payload = json!({
            "worker_id": self.config.worker_id,
            "hostname": self.config.hostname,
            "capabilities": ["verify", "policy_enforced_shell", "tls_rustls", std::env::consts::OS]
        });
        let (status, _) = http_post_json(
            &self.config.api_url,
            "/api/workers/register",
            self.config.api_token.as_deref(),
            self.config.allow_insecure_http,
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
        validate_api_transport(&self.config.api_url, self.config.allow_insecure_http)?;
        let (status, body) = http_post_json(
            &self.config.api_url,
            "/api/workers/claim",
            self.config.api_token.as_deref(),
            self.config.allow_insecure_http,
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
                    self.config.allow_insecure_http,
                    &complete_payload,
                )
                .await?;
                return Ok(true);
            }
        }

        // Execute verified commands sequentially inside workspace_root with strict timeout & output limits.
        let timeout_secs = self.config.command_timeout_secs.max(1);
        let mut combined_output = String::new();
        let mut all_passed = true;
        let mut last_code = 0i32;

        for cmd in &job.commands {
            let output = run_shell_command(&self.config.workspace_root, cmd, timeout_secs).await;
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
                    last_code = if err.contains("timed out") { 124 } else { 1 };
                    all_passed = false;
                    combined_output.push_str(&format!("$ {cmd}\nERROR: {err}\n"));
                    break;
                }
            }
        }

        let safe_output = truncate_and_redact_output(&combined_output, MAX_OUTPUT_BYTES);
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
            "output": safe_output
        });

        let (c_status, _) = http_post_json(
            &self.config.api_url,
            &format!("/api/workers/jobs/{}/complete", job.job_id),
            self.config.api_token.as_deref(),
            self.config.allow_insecure_http,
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
/// enforcing an explicit execution timeout across Linux, macOS, and Windows.
async fn run_shell_command(
    cwd: &Path,
    command: &str,
    timeout_secs: u64,
) -> Result<(i32, String), String> {
    let tokens = parse_command_tokens(command)?;
    let (exe, args) = tokens
        .split_first()
        .ok_or_else(|| "Empty command".to_string())?;

    if exe.eq_ignore_ascii_case("echo") {
        return Ok((0, args.join(" ")));
    }

    let child_future = Command::new(exe).args(args).current_dir(cwd).output();
    let output = tokio::time::timeout(Duration::from_secs(timeout_secs), child_future)
        .await
        .map_err(|_| format!("Command '{exe}' timed out after {timeout_secs}s"))?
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

/// Sends a JSON POST request using pure-Rust `reqwest` + `rustls-tls` (supports HTTPS + TLS certificate validation).
pub async fn http_post_json(
    base_url: &str,
    path: &str,
    token: Option<&str>,
    allow_insecure_http: bool,
    payload: &Value,
) -> Result<(u16, Value), String> {
    validate_api_transport(base_url, allow_insecure_http)?;
    let url = format!("{}{}", base_url.trim_end_matches('/'), path);

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Failed to initialize HTTPS client: {e}"))?;

    let mut req = client.post(&url).json(payload);
    if let Some(tok) = token {
        req = req.bearer_auth(tok);
    }

    let resp = req
        .send()
        .await
        .map_err(|e| format!("HTTP request to {url} failed: {e}"))?;
    let status = resp.status().as_u16();
    let text = resp
        .text()
        .await
        .map_err(|e| format!("Failed to read HTTP response body: {e}"))?;
    let json_val =
        serde_json::from_str::<Value>(text.trim()).unwrap_or_else(|_| json!({ "raw": text.trim() }));
    Ok((status, json_val))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ptechstack_api::{build_router, ApiState};
    use std::sync::Arc;
    use tempfile::tempdir;
    use tokio::net::TcpListener;

    #[test]
    fn enforces_https_for_remote_urls_and_redacts_secrets() {
        // Remote plaintext HTTP rejected by default
        assert!(validate_api_transport("http://api.ptechstack.example:8080", false).is_err());
        // Remote HTTPS accepted
        assert!(validate_api_transport("https://api.ptechstack.example", false).is_ok());
        // Local loopback HTTP accepted for dev
        assert!(validate_api_transport("http://127.0.0.1:8080", false).is_ok());
        assert!(validate_api_transport("http://localhost:8080", false).is_ok());

        // Secret redaction & output byte cap
        let raw = "Authorization: Bearer super_secret_tok\nghp_1234567890abcdef\nsk-live-abcdef\nnormal output";
        let clean = truncate_and_redact_output(raw, 2048);
        assert!(!clean.contains("super_secret_tok"));
        assert!(!clean.contains("ghp_1234567890abcdef"));
        assert!(!clean.contains("sk-live-abcdef"));
        assert!(clean.contains("[REDACTED]"));
        assert!(clean.contains("normal output"));

        let huge = "a".repeat(500);
        let clipped = truncate_and_redact_output(&huge, 64);
        assert!(clipped.contains("output truncated"));
    }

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
            command_timeout_secs: 30,
            allow_insecure_http: false,
        });
        runner.register().await.unwrap();

        // 1. Enqueue safe verification job -> should succeed & write EvidenceReport
        let (st, _) = http_post_json(
            &api_url,
            "/api/workers/jobs",
            None,
            false,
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
            false,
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
