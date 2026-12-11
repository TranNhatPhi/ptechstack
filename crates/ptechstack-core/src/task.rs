use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TaskState {
    Created,
    Planning,
    WaitingApproval,
    Implementing,
    Testing,
    Reviewing,
    Verifying,
    Completed,
    Blocked,
    Failed,
    Cancelled,
    NeedsRevision,
    Paused,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentAssignment {
    pub role: String,
    pub provider: String,
    #[serde(default)]
    pub read_only: bool,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub worktree_path: Option<PathBuf>,
    pub assigned_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskEvent {
    pub timestamp: DateTime<Utc>,
    pub actor: String,
    pub event_type: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskContract {
    pub task_id: String,
    pub project_id: String,
    #[serde(default)]
    pub workflow_id: Option<String>,
    pub title: String,
    pub objective: String,
    #[serde(default)]
    pub pinned_commit_sha: Option<String>,
    #[serde(default)]
    pub constraints: Vec<String>,
    pub acceptance_criteria: Vec<String>,
    pub verification: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskRun {
    pub contract: TaskContract,
    pub state: TaskState,
    pub plan_approved: bool,
    pub reproduction_confirmed: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub history: Vec<String>,
    #[serde(default)]
    pub assignments: Vec<AgentAssignment>,
    #[serde(default)]
    pub events: Vec<TaskEvent>,
}

impl TaskRun {
    pub fn new(contract: TaskContract) -> Self {
        let now = Utc::now();
        let initial_event = TaskEvent {
            timestamp: now,
            actor: "system".to_string(),
            event_type: "task_created".to_string(),
            message: format!("Created task '{}' ({})", contract.title, contract.task_id),
        };
        Self {
            contract,
            state: TaskState::Created,
            plan_approved: false,
            reproduction_confirmed: false,
            created_at: now,
            updated_at: now,
            history: vec!["CREATED".to_string()],
            assignments: Vec::new(),
            events: vec![initial_event],
        }
    }

    pub fn record_event(
        &mut self,
        actor: impl Into<String>,
        event_type: impl Into<String>,
        message: impl Into<String>,
    ) {
        let now = Utc::now();
        self.updated_at = now;
        self.events.push(TaskEvent {
            timestamp: now,
            actor: actor.into(),
            event_type: event_type.into(),
            message: message.into(),
        });
    }
}
