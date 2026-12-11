use ptechstack_core::{EvidenceReport, TaskRun};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("JSON error at {path}: {source}")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },

    #[error("Task '{0}' not found in .ptechstack/runs/")]
    NotFound(String),
}

pub struct TaskStore {
    root: PathBuf,
}

impl TaskStore {
    pub fn new(project_root: &Path) -> Self {
        Self {
            root: project_root.to_path_buf(),
        }
    }

    pub fn runs_dir(&self) -> PathBuf {
        self.root.join(".ptechstack").join("runs")
    }

    pub fn evidence_dir(&self) -> PathBuf {
        self.root.join(".ptechstack").join("evidence")
    }

    pub fn task_path(&self, task_id: &str) -> PathBuf {
        self.runs_dir().join(format!("{task_id}.json"))
    }

    pub fn evidence_path(&self, task_id: &str) -> PathBuf {
        self.evidence_dir().join(format!("{task_id}.json"))
    }

    pub fn save(&self, run: &TaskRun) -> Result<PathBuf, StoreError> {
        let dir = self.runs_dir();
        fs::create_dir_all(&dir).map_err(|source| StoreError::Io {
            path: dir.clone(),
            source,
        })?;
        let path = self.task_path(&run.contract.task_id);
        let json = serde_json::to_string_pretty(run).map_err(|source| StoreError::Json {
            path: path.clone(),
            source,
        })?;
        fs::write(&path, json).map_err(|source| StoreError::Io {
            path: path.clone(),
            source,
        })?;
        Ok(path)
    }

    pub fn load(&self, task_id: &str) -> Result<TaskRun, StoreError> {
        let path = self.task_path(task_id);
        if !path.is_file() {
            return Err(StoreError::NotFound(task_id.to_string()));
        }
        let raw = fs::read_to_string(&path).map_err(|source| StoreError::Io {
            path: path.clone(),
            source,
        })?;
        serde_json::from_str(&raw).map_err(|source| StoreError::Json { path, source })
    }

    pub fn load_evidence(&self, task_id: &str) -> Result<Option<EvidenceReport>, StoreError> {
        let path = self.evidence_path(task_id);
        if !path.is_file() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&path).map_err(|source| StoreError::Io {
            path: path.clone(),
            source,
        })?;
        let report: EvidenceReport =
            serde_json::from_str(&raw).map_err(|source| StoreError::Json { path, source })?;
        Ok(Some(report))
    }

    pub fn list(&self) -> Result<Vec<TaskRun>, StoreError> {
        let dir = self.runs_dir();
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut runs = Vec::new();
        for entry in fs::read_dir(&dir).map_err(|source| StoreError::Io {
            path: dir.clone(),
            source,
        })? {
            let entry = entry.map_err(|source| StoreError::Io {
                path: dir.clone(),
                source,
            })?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let raw = fs::read_to_string(&path).map_err(|source| StoreError::Io {
                path: path.clone(),
                source,
            })?;
            if let Ok(run) = serde_json::from_str::<TaskRun>(&raw) {
                runs.push(run);
            }
        }
        runs.sort_by(|a, b| a.contract.task_id.cmp(&b.contract.task_id));
        Ok(runs)
    }

    /// Renders a provider-agnostic Markdown Task Packet ready to hand to Claude Code, Gemini CLI, Codex, or ChatGPT Web.
    pub fn write_task_packet(&self, run: &TaskRun) -> Result<PathBuf, StoreError> {
        let dir = self.runs_dir();
        fs::create_dir_all(&dir).map_err(|source| StoreError::Io {
            path: dir.clone(),
            source,
        })?;

        let mut md = String::new();
        md.push_str(&format!(
            "# Task Packet: {} — {}\n\n",
            run.contract.task_id, run.contract.title
        ));
        md.push_str(&format!("- **Project**: {}\n", run.contract.project_id));
        md.push_str(&format!(
            "- **Workflow**: {}\n",
            run.contract
                .workflow_id
                .as_deref()
                .unwrap_or("feature-development")
        ));
        md.push_str(&format!("- **Current State**: {:?}\n", run.state));
        md.push_str(&format!("- **Plan Approved**: {}\n\n", run.plan_approved));

        md.push_str("## Objective\n\n");
        md.push_str(&format!("{}\n\n", run.contract.objective));

        md.push_str("## Constraints\n\n");
        if run.contract.constraints.is_empty() {
            md.push_str("- Follow project rules and Ptechstack safety policies.\n");
        } else {
            for c in &run.contract.constraints {
                md.push_str(&format!("- {c}\n"));
            }
        }

        md.push_str("\n## Acceptance Criteria\n\n");
        for ac in &run.contract.acceptance_criteria {
            md.push_str(&format!("- [ ] {ac}\n"));
        }

        md.push_str("\n## Required Verification\n\n");
        for v in &run.contract.verification {
            md.push_str(&format!("- `{v}`\n"));
        }

        if !run.assignments.is_empty() {
            md.push_str("\n## Agent Assignments\n\n");
            for a in &run.assignments {
                let mode = if a.read_only { "read-only" } else { "read-write" };
                let branch = a.branch.as_deref().unwrap_or("main");
                md.push_str(&format!(
                    "- **{}** -> `{}` ({mode}, branch: `{branch}`)\n",
                    a.role, a.provider
                ));
            }
        }

        let path = dir.join(format!("{}-packet.md", run.contract.task_id));
        fs::write(&path, md).map_err(|source| StoreError::Io {
            path: path.clone(),
            source,
        })?;
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ptechstack_core::TaskContract;
    use tempfile::tempdir;

    #[test]
    fn persists_loads_lists_and_renders_task_packet() {
        let tmp = tempdir().unwrap();
        let store = TaskStore::new(tmp.path());
        let run = TaskRun::new(TaskContract {
            task_id: "TASK-042".to_string(),
            project_id: "ptechstack".to_string(),
            workflow_id: Some("feature-development".to_string()),
            title: "Add worktree isolation".to_string(),
            objective: "Isolate multi-agent runs in dedicated Git worktrees".to_string(),
            pinned_commit_sha: None,
            constraints: vec!["Read-only reviewers cannot write files".to_string()],
            acceptance_criteria: vec!["Worktree branch created cleanly".to_string()],
            verification: vec!["cargo test".to_string()],
        });

        store.save(&run).unwrap();
        let loaded = store.load("TASK-042").unwrap();
        assert_eq!(loaded.contract.task_id, "TASK-042");
        assert_eq!(store.list().unwrap().len(), 1);

        let packet_path = store.write_task_packet(&loaded).unwrap();
        let packet_text = fs::read_to_string(packet_path).unwrap();
        assert!(packet_text.contains("TASK-042"));
        assert!(packet_text.contains("Add worktree isolation"));
    }
}
