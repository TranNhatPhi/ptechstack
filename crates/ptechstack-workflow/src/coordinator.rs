use chrono::Utc;
use ptechstack_core::{AgentAssignment, TaskRun};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleRouting {
    pub role: &'static str,
    pub primary_provider: &'static str,
    pub secondary_provider: &'static str,
    pub default_read_only: bool,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CoordinatorError {
    #[error(
        "Independent review violation: reviewer provider '{provider}' already implemented task '{task_id}'. Assign a different provider or pass allow_same_provider=true."
    )]
    NonIndependentReviewer { task_id: String, provider: String },
}

pub struct Coordinator;

impl Coordinator {
    /// Default Coordinator + Specialists routing table from the Ptechstack architecture.
    pub fn default_routing() -> Vec<RoleRouting> {
        vec![
            RoleRouting {
                role: "planner",
                primary_provider: "chatgpt-web",
                secondary_provider: "claude-code",
                default_read_only: true,
            },
            RoleRouting {
                role: "architect",
                primary_provider: "claude-code",
                secondary_provider: "gemini-cli",
                default_read_only: true,
            },
            RoleRouting {
                role: "developer",
                primary_provider: "claude-code",
                secondary_provider: "codex",
                default_read_only: false,
            },
            RoleRouting {
                role: "reviewer",
                primary_provider: "gemini-cli",
                secondary_provider: "codex",
                default_read_only: true,
            },
            RoleRouting {
                role: "tester",
                primary_provider: "codex",
                secondary_provider: "claude-code",
                default_read_only: false,
            },
        ]
    }

    pub fn recommended_provider(role: &str) -> &'static str {
        Self::default_routing()
            .into_iter()
            .find(|r| r.role == role)
            .map(|r| r.primary_provider)
            .unwrap_or("claude-code")
    }

    pub fn is_role_read_only_by_default(role: &str) -> bool {
        Self::default_routing()
            .into_iter()
            .find(|r| r.role == role)
            .map(|r| r.default_read_only)
            .unwrap_or(role == "reviewer" || role == "architect" || role == "planner")
    }

    /// Assigns an agent role/provider to a task, enforcing independent review across providers.
    pub fn assign(
        run: &mut TaskRun,
        role: &str,
        provider: &str,
        branch: Option<String>,
        worktree_path: Option<PathBuf>,
        allow_same_provider: bool,
    ) -> Result<AgentAssignment, CoordinatorError> {
        if role == "reviewer" && !allow_same_provider {
            let same_as_dev = run
                .assignments
                .iter()
                .any(|a| a.role == "developer" && a.provider == provider);
            if same_as_dev {
                return Err(CoordinatorError::NonIndependentReviewer {
                    task_id: run.contract.task_id.clone(),
                    provider: provider.to_string(),
                });
            }
        }

        let read_only = Self::is_role_read_only_by_default(role);
        let assignment = AgentAssignment {
            role: role.to_string(),
            provider: provider.to_string(),
            read_only,
            branch,
            worktree_path,
            assigned_at: Utc::now(),
        };

        run.assignments.retain(|a| a.role != role);
        run.assignments.push(assignment.clone());
        run.record_event(
            "coordinator",
            "agent_assigned",
            format!("Assigned role '{role}' to provider '{provider}' (read_only={read_only})"),
        );

        Ok(assignment)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ptechstack_core::TaskContract;

    fn sample_run() -> TaskRun {
        TaskRun::new(TaskContract {
            task_id: "TASK-100".to_string(),
            project_id: "demo".to_string(),
            workflow_id: Some("feature-development".to_string()),
            title: "Multi-agent check".to_string(),
            objective: "Ensure independent review".to_string(),
            pinned_commit_sha: None,
            constraints: vec![],
            acceptance_criteria: vec!["Independent reviewer enforced".to_string()],
            verification: vec!["unit_tests".to_string()],
        })
    }

    #[test]
    fn enforces_independent_reviewer_provider() {
        let mut run = sample_run();
        Coordinator::assign(&mut run, "developer", "claude-code", None, None, false).unwrap();

        let err =
            Coordinator::assign(&mut run, "reviewer", "claude-code", None, None, false).unwrap_err();
        assert_eq!(
            err,
            CoordinatorError::NonIndependentReviewer {
                task_id: "TASK-100".to_string(),
                provider: "claude-code".to_string()
            }
        );

        let rev =
            Coordinator::assign(&mut run, "reviewer", "gemini-cli", None, None, false).unwrap();
        assert!(rev.read_only);
        assert_eq!(rev.provider, "gemini-cli");
    }
}
