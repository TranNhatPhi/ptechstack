use chrono::Utc;
use ptechstack_core::{
    CheckResult, EvidenceReport, ProjectConfig, ReviewVerdict, TaskContract, TaskRun, WorkflowTier,
};
use ptechstack_registry::Registry;
use ptechstack_workflow::{
    build_handoff_packet, detect_git_head_sha, save_handoff_packet, BudgetAnalyzer, TaskStore,
};
use serde_json::{json, Value};
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;

pub const MCP_PROTOCOL_VERSION: &str = "2024-11-05";
pub const SERVER_NAME: &str = "ptechstack-mcp";
pub const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct McpServer {
    project_root: PathBuf,
}

impl McpServer {
    pub fn new(project_root: PathBuf) -> Self {
        Self { project_root }
    }

    /// Runs the JSON-RPC 2.0 MCP server loop over stdin/stdout (newline-delimited JSON).
    pub fn serve_stdio(&self) -> io::Result<()> {
        let stdin = io::stdin();
        let mut stdout = io::stdout();

        for line in stdin.lock().lines() {
            let line = line?;
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(response) = self.handle_raw_line(trimmed) {
                let serialized = serde_json::to_string(&response).unwrap_or_else(|e| {
                    json!({
                        "jsonrpc": "2.0",
                        "id": Value::Null,
                        "error": { "code": -32603, "message": format!("Serialization error: {e}") }
                    })
                    .to_string()
                });
                writeln!(stdout, "{serialized}")?;
                stdout.flush()?;
            }
        }
        Ok(())
    }

    /// Runs the JSON-RPC 2.0 MCP server over HTTP (One Core native Rust transport — zero external HTTP crate needed).
    /// Supports GET /health, GET /.well-known/mcp.json, OPTIONS CORS preflight, and POST /mcp.
    pub fn serve_http(&self, host: &str, port: u16) -> io::Result<()> {
        let addr = format!("{host}:{port}");
        let listener = TcpListener::bind(&addr)?;
        eprintln!(
            "Ptechstack Rust MCP HTTP server v{SERVER_VERSION} listening on http://{addr}/mcp (project={})",
            self.project_root.display()
        );
        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let _ = self.handle_tcp_stream(stream);
                }
                Err(err) => {
                    eprintln!("MCP HTTP accept error: {err}");
                }
            }
        }
        Ok(())
    }

    fn handle_tcp_stream(&self, mut stream: TcpStream) -> io::Result<()> {
        let mut reader = BufReader::new(stream.try_clone()?);
        let mut request_line = String::new();
        if reader.read_line(&mut request_line)? == 0 {
            return Ok(());
        }
        let mut parts = request_line.split_whitespace();
        let method = parts.next().unwrap_or("GET");
        let path = parts.next().unwrap_or("/");

        let mut content_length: usize = 0;
        loop {
            let mut header = String::new();
            if reader.read_line(&mut header)? == 0 {
                break;
            }
            let trimmed = header.trim();
            if trimmed.is_empty() {
                break;
            }
            if let Some((k, v)) = trimmed.split_once(':') {
                if k.eq_ignore_ascii_case("content-length") {
                    content_length = v.trim().parse::<usize>().unwrap_or(0).min(2 * 1024 * 1024);
                }
            }
        }

        let mut body_bytes = vec![0u8; content_length];
        if content_length > 0 {
            reader.read_exact(&mut body_bytes)?;
        }
        let body = String::from_utf8_lossy(&body_bytes);

        let (status, payload) = self.dispatch_http(method, path, &body);
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json; charset=utf-8\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type, Authorization\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
            payload.len()
        );
        stream.write_all(response.as_bytes())?;
        stream.flush()
    }

    pub fn dispatch_http(&self, method: &str, path: &str, body: &str) -> (&'static str, String) {
        let clean_path = path.split('?').next().unwrap_or(path);
        match (method, clean_path) {
            ("OPTIONS", _) => ("204 No Content", String::new()),
            ("GET", "/health") => (
                "200 OK",
                json!({
                    "ok": true,
                    "server": SERVER_NAME,
                    "version": SERVER_VERSION,
                    "protocol": MCP_PROTOCOL_VERSION,
                    "transport": "rust-http",
                    "tools": 8
                })
                .to_string(),
            ),
            ("GET", "/.well-known/mcp.json") => (
                "200 OK",
                json!({
                    "name": SERVER_NAME,
                    "version": SERVER_VERSION,
                    "protocolVersion": MCP_PROTOCOL_VERSION,
                    "endpoint": "/mcp",
                    "tools": Self::tool_definitions()
                })
                .to_string(),
            ),
            ("POST", "/mcp" | "/") => match self.handle_raw_line(body) {
                Some(resp) => ("200 OK", resp.to_string()),
                None => ("202 Accepted", String::new()),
            },
            _ => (
                "404 Not Found",
                json!({ "error": "Not found. Use GET /health, GET /.well-known/mcp.json, or POST /mcp." }).to_string(),
            ),
        }
    }

    pub fn handle_raw_line(&self, raw: &str) -> Option<Value> {
        let req: Value = match serde_json::from_str(raw) {
            Ok(v) => v,
            Err(e) => {
                return Some(json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("Parse error: {e}") }
                }));
            }
        };
        self.handle_request(&req)
    }

    pub fn handle_request(&self, req: &Value) -> Option<Value> {
        let method = req.get("method").and_then(Value::as_str).unwrap_or("");
        let id = req.get("id").cloned();

        // Notifications (no id) do not receive a response in JSON-RPC 2.0.
        if id.is_none() && method.starts_with("notifications/") {
            return None;
        }
        let resp_id = id.unwrap_or(Value::Null);

        let result = match method {
            "initialize" => Ok(json!({
                "protocolVersion": MCP_PROTOCOL_VERSION,
                "capabilities": {
                    "tools": {}
                },
                "serverInfo": {
                    "name": SERVER_NAME,
                    "version": SERVER_VERSION
                }
            })),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({ "tools": Self::tool_definitions() })),
            "tools/call" => self.handle_tool_call(req.get("params").unwrap_or(&Value::Null)),
            _ => Err((-32601, format!("Method not found: {method}"))),
        };

        match result {
            Ok(val) => Some(json!({
                "jsonrpc": "2.0",
                "id": resp_id,
                "result": val
            })),
            Err((code, message)) => Some(json!({
                "jsonrpc": "2.0",
                "id": resp_id,
                "error": { "code": code, "message": message }
            })),
        }
    }

    pub fn tool_definitions() -> Value {
        json!([
            {
                "name": "ptechstack.get_project_context",
                "description": "Return compact Progressive Disclosure project context (rules, skill index, workflows, policies) without loading full skill bodies.",
                "inputSchema": {
                    "type": "object",
                    "properties": {},
                    "additionalProperties": false
                }
            },
            {
                "name": "ptechstack.search_skills",
                "description": "Search available Ptechstack skills by keyword or name and lazily return matching SKILL.md bodies on demand.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "query": { "type": "string", "description": "Skill name or keyword (e.g. 'code-review', 'tdd', 'security')" },
                        "include_body": { "type": "boolean", "default": true }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "ptechstack.get_workflow",
                "description": "Retrieve a workflow definition including ordered steps, roles, approval gates, and completion requirements.",
                "inputSchema": {
                    "type": "object",
                    "required": ["workflow_id"],
                    "properties": {
                        "workflow_id": { "type": "string" }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "ptechstack.get_token_budget",
                "description": "Audit always-on rule files vs lazy-loaded skill assets and report per-turn input token savings.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "max_always_on": { "type": "integer", "default": 800 }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "ptechstack.create_task",
                "description": "Create a Ptechstack Task Contract and compact Markdown Task Packet under .ptechstack/runs/.",
                "inputSchema": {
                    "type": "object",
                    "required": ["task_id", "title", "objective"],
                    "properties": {
                        "task_id": { "type": "string" },
                        "title": { "type": "string" },
                        "objective": { "type": "string" },
                        "tier": { "type": "string", "enum": ["quick", "standard", "strict"], "default": "standard" },
                        "constraints": { "type": "array", "items": { "type": "string" } },
                        "acceptance_criteria": { "type": "array", "items": { "type": "string" } }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "ptechstack.get_task_status",
                "description": "Inspect a task's lifecycle state, plan approval, agent assignments, and evidence report (or list all tasks when task_id is omitted).",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "task_id": { "type": "string" }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "ptechstack.submit_review",
                "description": "Record an independent read-only review verdict (approved, needs_revision, or blocked) into the task's evidence report.",
                "inputSchema": {
                    "type": "object",
                    "required": ["task_id", "verdict", "summary"],
                    "properties": {
                        "task_id": { "type": "string" },
                        "verdict": { "type": "string", "enum": ["approved", "needs_revision", "blocked"] },
                        "summary": { "type": "string" },
                        "reviewer_provider": { "type": "string" }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "ptechstack.get_handoff_packet",
                "description": "Return a typed, token-bounded cross-AI handoff packet (goal, pinned_commit_sha, changed files, test status, next_action) on demand without paying for transcript history.",
                "inputSchema": {
                    "type": "object",
                    "required": ["task_id"],
                    "properties": {
                        "task_id": { "type": "string" },
                        "from_provider": { "type": "string", "default": "claude-code" },
                        "to_provider": { "type": "string", "default": "gemini-cli" },
                        "max_tokens": { "type": "integer", "default": 2000 }
                    },
                    "additionalProperties": false
                }
            }
        ])
    }

    fn handle_tool_call(&self, params: &Value) -> Result<Value, (i32, String)> {
        let name = params
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| (-32602, "Missing tool name".to_string()))?;
        let args = params.get("arguments").unwrap_or(&Value::Null);

        let payload = match name {
            "ptechstack.get_project_context" => self.tool_get_project_context(),
            "ptechstack.search_skills" => self.tool_search_skills(args),
            "ptechstack.get_workflow" => self.tool_get_workflow(args),
            "ptechstack.get_token_budget" => self.tool_get_token_budget(args),
            "ptechstack.create_task" => self.tool_create_task(args),
            "ptechstack.get_task_status" => self.tool_get_task_status(args),
            "ptechstack.submit_review" => self.tool_submit_review(args),
            "ptechstack.get_handoff_packet" => self.tool_get_handoff_packet(args),
            _ => return Err((-32602, format!("Unknown tool: {name}"))),
        };

        match payload {
            Ok(data) => {
                let text = serde_json::to_string_pretty(&data).unwrap_or_else(|_| "{}".to_string());
                Ok(json!({
                    "content": [{ "type": "text", "text": text }],
                    "isError": false
                }))
            }
            Err(err_msg) => Ok(json!({
                "content": [{ "type": "text", "text": err_msg }],
                "isError": true
            })),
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
            let pack_root = self.project_root.join(".ptechstack").join("packs").join(&pack.name);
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

    fn tool_get_project_context(&self) -> Result<Value, String> {
        let config = self.load_config();
        let registry = self.load_registry(&config);

        let skills_index: Vec<Value> = registry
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

        let workflows: Vec<Value> = registry
            .workflows
            .values()
            .map(|w| {
                json!({
                    "id": w.id,
                    "version": w.version,
                    "steps": w.steps.iter().map(|st| &st.skill).collect::<Vec<_>>()
                })
            })
            .collect();

        let policies: Vec<String> = registry.policies.keys().cloned().collect();

        Ok(json!({
            "project_name": config.project_name,
            "description": config.description,
            "project_rules": config.project_rules,
            "skills_index": skills_index,
            "workflows": workflows,
            "policies": policies
        }))
    }

    fn tool_search_skills(&self, args: &Value) -> Result<Value, String> {
        let config = self.load_config();
        let registry = self.load_registry(&config);
        let query = args
            .get("query")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_lowercase();
        let include_body = args
            .get("include_body")
            .and_then(Value::as_bool)
            .unwrap_or(true);

        let matches: Vec<Value> = registry
            .skills
            .values()
            .filter(|s| {
                query.is_empty()
                    || s.name().to_lowercase().contains(&query)
                    || s.frontmatter.description.to_lowercase().contains(&query)
                    || s.frontmatter
                        .tags
                        .iter()
                        .any(|t| t.to_lowercase().contains(&query))
            })
            .map(|s| {
                if include_body {
                    json!({
                        "name": s.name(),
                        "version": s.frontmatter.version,
                        "read_only": s.is_read_only(),
                        "description": s.frontmatter.description.trim(),
                        "body": s.body
                    })
                } else {
                    json!({
                        "name": s.name(),
                        "version": s.frontmatter.version,
                        "read_only": s.is_read_only(),
                        "description": s.frontmatter.description.trim()
                    })
                }
            })
            .collect();

        Ok(json!({ "count": matches.len(), "skills": matches }))
    }

    fn tool_get_workflow(&self, args: &Value) -> Result<Value, String> {
        let workflow_id = args
            .get("workflow_id")
            .and_then(Value::as_str)
            .ok_or_else(|| "Missing required argument: workflow_id".to_string())?;
        let config = self.load_config();
        let registry = self.load_registry(&config);
        let wf = registry
            .workflows
            .get(workflow_id)
            .ok_or_else(|| format!("Workflow '{workflow_id}' not found"))?;
        serde_json::to_value(wf).map_err(|e| e.to_string())
    }

    fn tool_get_token_budget(&self, args: &Value) -> Result<Value, String> {
        let max_always_on = args
            .get("max_always_on")
            .and_then(Value::as_u64)
            .unwrap_or(800) as usize;
        let report = BudgetAnalyzer::analyze(&self.project_root, max_always_on);
        serde_json::to_value(report).map_err(|e| e.to_string())
    }

    fn tool_create_task(&self, args: &Value) -> Result<Value, String> {
        let task_id = args
            .get("task_id")
            .and_then(Value::as_str)
            .ok_or_else(|| "Missing required argument: task_id".to_string())?;
        let title = args
            .get("title")
            .and_then(Value::as_str)
            .ok_or_else(|| "Missing required argument: title".to_string())?;
        let objective = args
            .get("objective")
            .and_then(Value::as_str)
            .ok_or_else(|| "Missing required argument: objective".to_string())?;
        let tier = match args.get("tier").and_then(Value::as_str).unwrap_or("standard") {
            "quick" => WorkflowTier::Quick,
            "strict" => WorkflowTier::Strict,
            _ => WorkflowTier::Standard,
        };

        let constraints = extract_string_array(args, "constraints");
        let mut acceptance_criteria = extract_string_array(args, "acceptance_criteria");
        if acceptance_criteria.is_empty() {
            acceptance_criteria.push("All acceptance criteria verified with automated tests".to_string());
        }

        let config = self.load_config();
        let contract = TaskContract {
            task_id: task_id.to_string(),
            project_id: config.project_name,
            workflow_id: Some(tier.default_workflow_id().to_string()),
            title: title.to_string(),
            objective: objective.to_string(),
            pinned_commit_sha: detect_git_head_sha(&self.project_root),
            constraints,
            acceptance_criteria,
            verification: vec!["unit_tests".to_string(), "code_review".to_string()],
        };

        let run = TaskRun::new(contract);
        let store = TaskStore::new(&self.project_root);
        let run_path = store.save(&run).map_err(|e| e.to_string())?;
        let packet_path = store.write_task_packet(&run).map_err(|e| e.to_string())?;

        Ok(json!({
            "task_id": task_id,
            "state": run.state,
            "workflow_id": run.contract.workflow_id,
            "run_file": run_path,
            "packet_file": packet_path
        }))
    }

    fn tool_get_task_status(&self, args: &Value) -> Result<Value, String> {
        let store = TaskStore::new(&self.project_root);
        if let Some(task_id) = args.get("task_id").and_then(Value::as_str) {
            let run = store.load(task_id).map_err(|e| e.to_string())?;
            let evidence = store.load_evidence(task_id).map_err(|e| e.to_string())?;
            Ok(json!({
                "task": run,
                "evidence": evidence
            }))
        } else {
            let runs = store.list().map_err(|e| e.to_string())?;
            Ok(json!({
                "count": runs.len(),
                "tasks": runs
            }))
        }
    }

    fn tool_submit_review(&self, args: &Value) -> Result<Value, String> {
        let task_id = args
            .get("task_id")
            .and_then(Value::as_str)
            .ok_or_else(|| "Missing required argument: task_id".to_string())?;
        let verdict_str = args
            .get("verdict")
            .and_then(Value::as_str)
            .ok_or_else(|| "Missing required argument: verdict".to_string())?;
        let summary = args
            .get("summary")
            .and_then(Value::as_str)
            .ok_or_else(|| "Missing required argument: summary".to_string())?;
        let reviewer_provider = args
            .get("reviewer_provider")
            .and_then(Value::as_str)
            .unwrap_or("mcp-reviewer");

        let verdict = match verdict_str {
            "approved" => ReviewVerdict::Approved,
            "needs_revision" => ReviewVerdict::NeedsRevision,
            "blocked" => ReviewVerdict::Blocked,
            other => return Err(format!("Invalid verdict '{other}'. Expected approved, needs_revision, or blocked.")),
        };

        let store = TaskStore::new(&self.project_root);
        let mut report = store
            .load_evidence(task_id)
            .map_err(|e| e.to_string())?
            .unwrap_or_else(|| EvidenceReport {
                task_id: task_id.to_string(),
                generated_at: Utc::now(),
                tests_passed: false,
                lint_passed: false,
                review_verdict: None,
                checks: Vec::new(),
                notes: Vec::new(),
            });

        report.review_verdict = Some(verdict);
        report.generated_at = Utc::now();
        report
            .notes
            .push(format!("[{reviewer_provider}] {verdict_str}: {summary}"));
        if report.checks.is_empty() {
            report.checks.push(CheckResult {
                name: "independent-review".to_string(),
                command: format!("mcp:{reviewer_provider}"),
                exit_code: if verdict == ReviewVerdict::Approved { 0 } else { 1 },
                passed: verdict == ReviewVerdict::Approved,
                duration_ms: 0,
                output_excerpt: summary.to_string(),
            });
        }

        let evidence_dir = store.evidence_dir();
        fs::create_dir_all(&evidence_dir).map_err(|e| e.to_string())?;
        let out_file = store.evidence_path(task_id);
        let serialized = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
        fs::write(&out_file, serialized).map_err(|e| e.to_string())?;

        Ok(json!({
            "task_id": task_id,
            "review_verdict": verdict,
            "evidence_file": out_file
        }))
    }

    fn tool_get_handoff_packet(&self, args: &Value) -> Result<Value, String> {
        let task_id = args
            .get("task_id")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| "Missing required argument: task_id".to_string())?;
        let from_provider = args
            .get("from_provider")
            .and_then(Value::as_str)
            .unwrap_or("claude-code");
        let to_provider = args
            .get("to_provider")
            .and_then(Value::as_str)
            .unwrap_or("gemini-cli");
        let max_tokens = args
            .get("max_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(2000) as usize;

        let store = TaskStore::new(&self.project_root);
        let run = store.load(task_id).map_err(|e| e.to_string())?;
        let evidence = store.load_evidence(task_id).unwrap_or(None);
        let packet = build_handoff_packet(
            &self.project_root,
            &run,
            evidence.as_ref(),
            from_provider,
            to_provider,
            max_tokens,
        );
        let _ = save_handoff_packet(&self.project_root, &packet);
        serde_json::to_value(&packet).map_err(|e| e.to_string())
    }
}

fn extract_string_array(args: &Value, key: &str) -> Vec<String> {
    args.get(key)
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn handles_initialize_tools_list_and_task_lifecycle() {
        let tmp = tempdir().unwrap();
        let server = McpServer::new(tmp.path().to_path_buf());

        let init = server
            .handle_raw_line(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#)
            .unwrap();
        assert_eq!(init["result"]["protocolVersion"], MCP_PROTOCOL_VERSION);

        let list = server
            .handle_raw_line(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#)
            .unwrap();
        assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 8);

        let created = server
            .handle_raw_line(
                r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"ptechstack.create_task","arguments":{"task_id":"TASK-MCP-1","title":"MCP smoke test","objective":"Verify MCP task creation","tier":"quick"}}}"#,
            )
            .unwrap();
        assert_eq!(created["result"]["isError"], false);

        let status = server
            .handle_raw_line(
                r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"ptechstack.get_task_status","arguments":{"task_id":"TASK-MCP-1"}}}"#,
            )
            .unwrap();
        assert_eq!(status["result"]["isError"], false);

        let review = server
            .handle_raw_line(
                r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"ptechstack.submit_review","arguments":{"task_id":"TASK-MCP-1","verdict":"approved","summary":"Looks solid","reviewer_provider":"gemini-cli"}}}"#,
            )
            .unwrap();
        assert_eq!(review["result"]["isError"], false);

        let handoff = server
            .handle_raw_line(
                r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"ptechstack.get_handoff_packet","arguments":{"task_id":"TASK-MCP-1","from_provider":"claude-code","to_provider":"gemini-cli"}}}"#,
            )
            .unwrap();
        assert_eq!(handoff["result"]["isError"], false);
        let handoff_text = handoff["result"]["content"][0]["text"].as_str().unwrap();
        assert!(handoff_text.contains("TASK-MCP-1"));
        assert!(handoff_text.contains("next_action"));

        let (health_status, health_body) = server.dispatch_http("GET", "/health", "");
        assert_eq!(health_status, "200 OK");
        assert!(health_body.contains("\"transport\":\"rust-http\""));

        let (rpc_status, rpc_body) = server.dispatch_http(
            "POST",
            "/mcp",
            r#"{"jsonrpc":"2.0","id":7,"method":"tools/list"}"#,
        );
        assert_eq!(rpc_status, "200 OK");
        assert!(rpc_body.contains("ptechstack.get_handoff_packet"));
    }
}
