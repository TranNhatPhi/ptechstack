use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerNode {
    pub worker_id: String,
    pub hostname: String,
    #[serde(default)]
    pub capabilities: Vec<String>,
    pub last_seen: DateTime<Utc>,
    pub status: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerJobStatus {
    Queued,
    Running,
    Succeeded,
    Failed,
    Rejected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerJob {
    pub job_id: String,
    pub task_id: String,
    pub commands: Vec<String>,
    pub status: WorkerJobStatus,
    pub assigned_worker: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub exit_code: Option<i32>,
    pub summary: Option<String>,
    pub output: Option<String>,
}

pub struct WorkerStore {
    root: PathBuf,
}

impl WorkerStore {
    pub fn new(project_root: &Path) -> Self {
        Self {
            root: project_root.to_path_buf(),
        }
    }

    fn workers_dir(&self) -> PathBuf {
        self.root.join(".ptechstack").join("workers")
    }

    fn registry_file(&self) -> PathBuf {
        self.workers_dir().join("registry.json")
    }

    fn jobs_dir(&self) -> PathBuf {
        self.workers_dir().join("jobs")
    }

    fn job_file(&self, job_id: &str) -> PathBuf {
        self.jobs_dir().join(format!("{job_id}.json"))
    }

    pub fn register_worker(
        &self,
        worker_id: String,
        hostname: String,
        capabilities: Vec<String>,
    ) -> io::Result<WorkerNode> {
        fs::create_dir_all(self.workers_dir())?;
        let mut nodes = self.list_workers();
        let node = WorkerNode {
            worker_id: worker_id.clone(),
            hostname,
            capabilities,
            last_seen: Utc::now(),
            status: "online".to_string(),
        };
        if let Some(existing) = nodes.iter_mut().find(|n| n.worker_id == worker_id) {
            *existing = node.clone();
        } else {
            nodes.push(node.clone());
        }
        let body = serde_json::to_string_pretty(&nodes)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        fs::write(self.registry_file(), body)?;
        Ok(node)
    }

    pub fn list_workers(&self) -> Vec<WorkerNode> {
        let Ok(raw) = fs::read_to_string(self.registry_file()) else {
            return Vec::new();
        };
        serde_json::from_str::<Vec<WorkerNode>>(&raw).unwrap_or_default()
    }

    pub fn enqueue_job(&self, task_id: String, commands: Vec<String>) -> io::Result<WorkerJob> {
        fs::create_dir_all(self.jobs_dir())?;
        let now = Utc::now();
        let nanos = now.timestamp_nanos_opt().unwrap_or(0).unsigned_abs();
        let job_id = format!("JOB-{}-{:06x}", now.format("%Y%m%d%H%M%S"), nanos % 0x100_0000);
        let job = WorkerJob {
            job_id: job_id.clone(),
            task_id,
            commands,
            status: WorkerJobStatus::Queued,
            assigned_worker: None,
            created_at: now,
            updated_at: now,
            exit_code: None,
            summary: None,
            output: None,
        };
        self.save_job(&job)?;
        Ok(job)
    }

    pub fn list_jobs(&self) -> Vec<WorkerJob> {
        let Ok(entries) = fs::read_dir(self.jobs_dir()) else {
            return Vec::new();
        };
        let mut jobs = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            if let Ok(raw) = fs::read_to_string(&path) {
                if let Ok(job) = serde_json::from_str::<WorkerJob>(&raw) {
                    jobs.push(job);
                }
            }
        }
        jobs.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        jobs
    }

    pub fn claim_next_job(&self, worker_id: &str) -> io::Result<Option<WorkerJob>> {
        let jobs = self.list_jobs();
        let Some(mut next) = jobs
            .into_iter()
            .find(|j| j.status == WorkerJobStatus::Queued)
        else {
            return Ok(None);
        };
        next.status = WorkerJobStatus::Running;
        next.assigned_worker = Some(worker_id.to_string());
        next.updated_at = Utc::now();
        self.save_job(&next)?;
        Ok(Some(next))
    }

    pub fn complete_job(
        &self,
        job_id: &str,
        worker_id: &str,
        status: WorkerJobStatus,
        exit_code: i32,
        summary: String,
        output: String,
    ) -> io::Result<Option<WorkerJob>> {
        let path = self.job_file(job_id);
        if !path.is_file() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&path)?;
        let mut job: WorkerJob = serde_json::from_str(&raw)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        job.assigned_worker = Some(worker_id.to_string());
        job.status = status;
        job.exit_code = Some(exit_code);
        job.summary = Some(summary);
        job.output = Some(output);
        job.updated_at = Utc::now();
        self.save_job(&job)?;
        Ok(Some(job))
    }

    fn save_job(&self, job: &WorkerJob) -> io::Result<()> {
        fs::create_dir_all(self.jobs_dir())?;
        let body = serde_json::to_string_pretty(job)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        fs::write(self.job_file(&job.job_id), body)
    }
}

pub fn marketplace_catalog() -> Vec<Value> {
    vec![
        json!({
            "id": "ptechstack-core",
            "name": "Ptechstack Core Registry",
            "category": "core",
            "source": "github:TranNhatPhi/ptechstack",
            "subdir": "registry",
            "local_example": "registry",
            "description": "5 foundational cross-AI skills (feature-planning, TDD, systematic-debugging, code-review, verification-before-completion), 5 workflows, and baseline safety policy.",
            "skills": ["feature-planning", "test-driven-development", "systematic-debugging", "code-review", "verification-before-completion"],
            "verified": true
        }),
        json!({
            "id": "ptechstack-claude-pack",
            "name": "Ptechstack + Claude Code Pack",
            "category": "claude",
            "source": "github:TranNhatPhi/ptechstack-claude-pack",
            "subdir": null,
            "local_example": "examples/ptechstack-claude-pack",
            "description": "Official Claude Code companion pack with subagent read-only review, security audit checklist, and Claude-optimized workflows.",
            "skills": ["claude-subagent-review", "security-audit"],
            "verified": true
        }),
        json!({
            "id": "ptechstack-nextjs-pack",
            "name": "Next.js App Router & TypeScript Pack",
            "category": "frontend",
            "source": "github:TranNhatPhi/ptechstack-nextjs-pack",
            "subdir": null,
            "local_example": "examples/ptechstack-nextjs-pack",
            "description": "App Router architecture, RSC/Client boundaries, Core Web Vitals & accessibility review skills.",
            "skills": ["nextjs-app-router", "frontend-perf-a11y"],
            "verified": true
        }),
        json!({
            "id": "ptechstack-python-ai-pack",
            "name": "Python AI & LLM Engineering Pack",
            "category": "ai-ml",
            "source": "github:TranNhatPhi/ptechstack-python-ai-pack",
            "subdir": null,
            "local_example": "examples/ptechstack-python-ai-pack",
            "description": "Typed Pydantic pipelines, LLM eval harnesses, and cost/latency audit skills for Python AI teams.",
            "skills": ["python-llm-pipeline", "llm-eval-cost-review"],
            "verified": true
        }),
        json!({
            "id": "ptechstack-rust-pack",
            "name": "Rust Systems & Backend Pack",
            "category": "rust",
            "source": "github:TranNhatPhi/ptechstack-rust-pack",
            "subdir": null,
            "local_example": "examples/ptechstack-rust-pack",
            "description": "Idiomatic Rust error handling, async Tokio safety, zero-warning Clippy verification, and security audit skills.",
            "skills": ["rust-systems-implementation", "rust-clippy-security-review"],
            "verified": true
        }),
        json!({
            "id": "ptechstack-pack-template",
            "name": "Community Pack Starter Template",
            "category": "template",
            "source": "github:TranNhatPhi/ptechstack-pack-template",
            "subdir": null,
            "local_example": "examples/community-pack-template",
            "description": "Starter GitHub Template Repository to build, validate, and publish your own team Ptechstack skill library.",
            "skills": ["pr-summary"],
            "verified": true
        }),
    ]
}
