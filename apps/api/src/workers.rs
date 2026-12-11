use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

const DEFAULT_LEASE_SECONDS: i64 = 120;

fn queue_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

fn default_max_attempts() -> u32 {
    3
}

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
    DeadLetter,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerJob {
    pub job_id: String,
    pub task_id: String,
    pub commands: Vec<String>,
    pub status: WorkerJobStatus,
    pub assigned_worker: Option<String>,
    #[serde(default)]
    pub fencing_token: u64,
    #[serde(default)]
    pub attempt: u32,
    #[serde(default = "default_max_attempts")]
    pub max_attempts: u32,
    #[serde(default)]
    pub lease_expires_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub idempotency_key: Option<String>,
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
        let _guard = queue_lock().lock().unwrap_or_else(|e| e.into_inner());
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
        self.enqueue_job_with_options(task_id, commands, None, default_max_attempts())
    }

    pub fn enqueue_job_with_options(
        &self,
        task_id: String,
        commands: Vec<String>,
        idempotency_key: Option<String>,
        max_attempts: u32,
    ) -> io::Result<WorkerJob> {
        let _guard = queue_lock().lock().unwrap_or_else(|e| e.into_inner());
        fs::create_dir_all(self.jobs_dir())?;

        // Deduplicate retries using idempotency_key when supplied.
        if let Some(key) = idempotency_key.as_deref().filter(|k| !k.trim().is_empty()) {
            if let Some(existing) = self
                .list_jobs_unlocked()
                .into_iter()
                .find(|j| j.idempotency_key.as_deref() == Some(key))
            {
                return Ok(existing);
            }
        }

        let now = Utc::now();
        let nanos = now.timestamp_nanos_opt().unwrap_or(0).unsigned_abs();
        let job_id = format!("JOB-{}-{:06x}", now.format("%Y%m%d%H%M%S"), nanos % 0x100_0000);
        let job = WorkerJob {
            job_id,
            task_id,
            commands,
            status: WorkerJobStatus::Queued,
            assigned_worker: None,
            fencing_token: 0,
            attempt: 0,
            max_attempts: max_attempts.max(1),
            lease_expires_at: None,
            idempotency_key,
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
        let _guard = queue_lock().lock().unwrap_or_else(|e| e.into_inner());
        self.list_jobs_unlocked()
    }

    fn list_jobs_unlocked(&self) -> Vec<WorkerJob> {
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
        jobs.sort_by_key(|a| a.created_at);
        jobs
    }

    /// Atomically reclaims expired worker leases (moving exhausted jobs to DeadLetter)
    /// and claims the oldest Queued job with a monotonically incremented fencing token.
    pub fn claim_next_job(&self, worker_id: &str) -> io::Result<Option<WorkerJob>> {
        self.claim_next_job_with_lease(worker_id, DEFAULT_LEASE_SECONDS)
    }

    pub fn claim_next_job_with_lease(
        &self,
        worker_id: &str,
        lease_seconds: i64,
    ) -> io::Result<Option<WorkerJob>> {
        let _guard = queue_lock().lock().unwrap_or_else(|e| e.into_inner());
        let now = Utc::now();
        let mut jobs = self.list_jobs_unlocked();

        // 1. Reclaim stale leases from crashed/disconnected workers.
        for job in &mut jobs {
            if job.status == WorkerJobStatus::Running
                && job.lease_expires_at.is_some_and(|exp| exp <= now)
            {
                if job.attempt >= job.max_attempts {
                    job.status = WorkerJobStatus::DeadLetter;
                    job.summary = Some(format!(
                        "Moved to dead-letter queue after {} expired/failed attempt(s)",
                        job.attempt
                    ));
                } else {
                    job.status = WorkerJobStatus::Queued;
                    job.assigned_worker = None;
                    job.lease_expires_at = None;
                }
                job.updated_at = now;
                self.save_job(job)?;
            }
        }

        // 2. Atomically claim oldest Queued job with incremented fencing_token.
        let Some(mut next) = jobs
            .into_iter()
            .find(|j| j.status == WorkerJobStatus::Queued)
        else {
            return Ok(None);
        };
        next.status = WorkerJobStatus::Running;
        next.assigned_worker = Some(worker_id.to_string());
        next.attempt = next.attempt.saturating_add(1);
        next.fencing_token = next.fencing_token.saturating_add(1);
        next.lease_expires_at = Some(now + Duration::seconds(lease_seconds.max(10)));
        next.updated_at = now;
        self.save_job(&next)?;
        Ok(Some(next))
    }

    /// Extends the active lease of a Running job if worker_id and fencing_token match.
    pub fn heartbeat_job(
        &self,
        job_id: &str,
        worker_id: &str,
        fencing_token: u64,
        extend_seconds: i64,
    ) -> io::Result<Option<WorkerJob>> {
        let _guard = queue_lock().lock().unwrap_or_else(|e| e.into_inner());
        let path = self.job_file(job_id);
        if !path.is_file() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&path)?;
        let mut job: WorkerJob = serde_json::from_str(&raw)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        if job.status != WorkerJobStatus::Running
            || job.assigned_worker.as_deref() != Some(worker_id)
            || job.fencing_token != fencing_token
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "Stale lease/fencing token for job '{job_id}' (expected token={}, got={fencing_token})",
                    job.fencing_token
                ),
            ));
        }

        let now = Utc::now();
        job.lease_expires_at = Some(now + Duration::seconds(extend_seconds.max(10)));
        job.updated_at = now;
        self.save_job(&job)?;
        Ok(Some(job))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn complete_job(
        &self,
        job_id: &str,
        worker_id: &str,
        fencing_token: Option<u64>,
        status: WorkerJobStatus,
        exit_code: i32,
        summary: String,
        output: String,
    ) -> io::Result<Option<WorkerJob>> {
        let _guard = queue_lock().lock().unwrap_or_else(|e| e.into_inner());
        let path = self.job_file(job_id);
        if !path.is_file() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&path)?;
        let mut job: WorkerJob = serde_json::from_str(&raw)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        // Enforce fencing token to prevent stale completion from a crashed/restarted worker.
        if fencing_token.is_some_and(|tok| tok != job.fencing_token) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "Stale fencing token for job '{job_id}' (expected {}, got {:?})",
                    job.fencing_token, fencing_token
                ),
            ));
        }

        job.assigned_worker = Some(worker_id.to_string());
        job.status = status;
        job.lease_expires_at = None;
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
        let final_path = self.job_file(&job.job_id);
        let tmp_path = self.jobs_dir().join(format!("{}.tmp", job.job_id));
        fs::write(&tmp_path, body)?;
        fs::rename(&tmp_path, &final_path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn enforces_idempotency_atomic_claim_fencing_and_dead_letter() {
        let tmp = tempdir().unwrap();
        let store = WorkerStore::new(tmp.path());

        // 1. Idempotency key deduplicates repeated enqueue calls
        let j1 = store
            .enqueue_job_with_options(
                "TASK-IDEM-1".to_string(),
                vec!["cargo test".to_string()],
                Some("idem-key-42".to_string()),
                2,
            )
            .unwrap();
        let j1_dup = store
            .enqueue_job_with_options(
                "TASK-IDEM-1".to_string(),
                vec!["cargo test".to_string()],
                Some("idem-key-42".to_string()),
                2,
            )
            .unwrap();
        assert_eq!(j1.job_id, j1_dup.job_id);

        // 2. Only one worker claims the job; second worker sees None
        let claimed1 = store.claim_next_job("worker-a").unwrap().unwrap();
        assert_eq!(claimed1.fencing_token, 1);
        assert_eq!(claimed1.attempt, 1);
        assert!(store.claim_next_job("worker-b").unwrap().is_none());

        // 3. Heartbeat with matching fencing token succeeds; wrong token fails
        assert!(store
            .heartbeat_job(&claimed1.job_id, "worker-a", 1, 60)
            .unwrap()
            .is_some());
        assert!(store
            .heartbeat_job(&claimed1.job_id, "worker-a", 99, 60)
            .is_err());

        // 4. Simulate expired lease -> reclaimed by worker-b with fencing_token = 2
        let mut expired = claimed1.clone();
        expired.lease_expires_at = Some(Utc::now() - Duration::seconds(5));
        store.save_job(&expired).unwrap();

        let claimed2 = store.claim_next_job("worker-b").unwrap().unwrap();
        assert_eq!(claimed2.fencing_token, 2);
        assert_eq!(claimed2.attempt, 2);

        // 5. Stale worker-a with old fencing_token=1 is rejected on complete
        let stale_complete = store.complete_job(
            &claimed2.job_id,
            "worker-a",
            Some(1),
            WorkerJobStatus::Succeeded,
            0,
            "stale".to_string(),
            String::new(),
        );
        assert!(stale_complete.is_err());

        // 6. Expiring lease again after max_attempts=2 moves job to DeadLetter
        let mut expired2 = claimed2.clone();
        expired2.lease_expires_at = Some(Utc::now() - Duration::seconds(5));
        store.save_job(&expired2).unwrap();
        assert!(store.claim_next_job("worker-c").unwrap().is_none());
        let jobs = store.list_jobs();
        assert_eq!(jobs[0].status, WorkerJobStatus::DeadLetter);
    }
}
