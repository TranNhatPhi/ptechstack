use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewVerdict {
    Approved,
    NeedsRevision,
    Blocked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckResult {
    pub name: String,
    pub command: String,
    pub exit_code: i32,
    pub passed: bool,
    pub duration_ms: u64,
    #[serde(default)]
    pub output_excerpt: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceReport {
    pub task_id: String,
    pub generated_at: DateTime<Utc>,
    pub tests_passed: bool,
    pub lint_passed: bool,
    pub review_verdict: Option<ReviewVerdict>,
    pub checks: Vec<CheckResult>,
    #[serde(default)]
    pub notes: Vec<String>,
}

impl EvidenceReport {
    pub fn has_recorded_evidence(&self) -> bool {
        !self.checks.is_empty()
    }

    pub fn is_review_approved(&self) -> bool {
        self.review_verdict == Some(ReviewVerdict::Approved)
    }
}
