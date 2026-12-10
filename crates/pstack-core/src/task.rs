use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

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
pub struct TaskContract {
    pub task_id: String,
    pub project_id: String,
    #[serde(default)]
    pub workflow_id: Option<String>,
    pub title: String,
    pub objective: String,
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
}

impl TaskRun {
    pub fn new(contract: TaskContract) -> Self {
        let now = Utc::now();
        Self {
            contract,
            state: TaskState::Created,
            plan_approved: false,
            reproduction_confirmed: false,
            created_at: now,
            updated_at: now,
            history: vec!["CREATED".to_string()],
        }
    }
}
