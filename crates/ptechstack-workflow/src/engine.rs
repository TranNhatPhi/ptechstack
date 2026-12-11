use chrono::Utc;
use ptechstack_core::{CompletionRequirement, EvidenceReport, TaskRun, TaskState, WorkflowDefinition};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum WorkflowError {
    #[error("Invalid task transition from {from:?} to {to:?}")]
    InvalidTransition { from: TaskState, to: TaskState },

    #[error("Task cannot complete without human plan approval")]
    ApprovalRequired,

    #[error("Verification gate failed: missing completion requirement '{0:?}'")]
    MissingCompletionRequirement(CompletionRequirement),

    #[error("Evidence report is required before completing a task")]
    MissingEvidence,
}

pub struct WorkflowEngine;

impl WorkflowEngine {
    /// Transitions a task through its lifecycle, strictly forbidding skipping verification gates.
    pub fn transition(
        run: &mut TaskRun,
        target: TaskState,
        workflow: &WorkflowDefinition,
        evidence: Option<&EvidenceReport>,
    ) -> Result<(), WorkflowError> {
        if !Self::is_allowed_edge(run.state, target) {
            return Err(WorkflowError::InvalidTransition {
                from: run.state,
                to: target,
            });
        }

        if target == TaskState::Implementing
            && workflow
                .completion
                .require
                .contains(&CompletionRequirement::PlanApproved)
            && !run.plan_approved
        {
            return Err(WorkflowError::ApprovalRequired);
        }

        if target == TaskState::Completed {
            let report = evidence.ok_or(WorkflowError::MissingEvidence)?;
            Self::check_completion_gates(run, workflow, report)?;
        }

        let prev = run.state;
        run.state = target;
        run.updated_at = Utc::now();
        run.history.push(format!("{target:?}").to_uppercase());
        run.record_event(
            "workflow_engine",
            "state_transition",
            format!("{prev:?} -> {target:?}"),
        );
        Ok(())
    }

    pub fn approve_plan(run: &mut TaskRun) {
        run.plan_approved = true;
        run.updated_at = Utc::now();
        run.history.push("PLAN_APPROVED".to_string());
        run.record_event("human", "plan_approved", "Human approved implementation plan");
    }

    fn is_allowed_edge(from: TaskState, to: TaskState) -> bool {
        use TaskState::*;

        if matches!(to, Blocked | Failed | Cancelled | Paused) && from != Completed {
            return true;
        }

        matches!(
            (from, to),
            (Created, Planning)
                | (Planning, WaitingApproval)
                | (Planning, Implementing)
                | (WaitingApproval, Implementing)
                | (WaitingApproval, NeedsRevision)
                | (NeedsRevision, Planning)
                | (NeedsRevision, Implementing)
                | (Implementing, Testing)
                | (Testing, Reviewing)
                | (Testing, Verifying)
                | (Testing, NeedsRevision)
                | (Reviewing, Verifying)
                | (Reviewing, NeedsRevision)
                | (Verifying, Completed)
                | (Verifying, NeedsRevision)
                | (Paused, Planning)
                | (Paused, Implementing)
                | (Paused, Testing)
                | (Paused, Reviewing)
                | (Paused, Verifying)
                | (Blocked, Planning)
                | (Blocked, Implementing)
        )
    }

    fn check_completion_gates(
        run: &TaskRun,
        workflow: &WorkflowDefinition,
        report: &EvidenceReport,
    ) -> Result<(), WorkflowError> {
        for req in &workflow.completion.require {
            match req {
                CompletionRequirement::TestsPassed => {
                    if !report.tests_passed {
                        return Err(WorkflowError::MissingCompletionRequirement(*req));
                    }
                }
                CompletionRequirement::LintPassed => {
                    if !report.lint_passed {
                        return Err(WorkflowError::MissingCompletionRequirement(*req));
                    }
                }
                CompletionRequirement::ReviewCompleted => {
                    if !report.is_review_approved() {
                        return Err(WorkflowError::MissingCompletionRequirement(*req));
                    }
                }
                CompletionRequirement::EvidenceRecorded => {
                    if !report.has_recorded_evidence() {
                        return Err(WorkflowError::MissingCompletionRequirement(*req));
                    }
                }
                CompletionRequirement::PlanApproved => {
                    if !run.plan_approved {
                        return Err(WorkflowError::MissingCompletionRequirement(*req));
                    }
                }
                CompletionRequirement::ReproductionConfirmed => {
                    if !run.reproduction_confirmed {
                        return Err(WorkflowError::MissingCompletionRequirement(*req));
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ptechstack_core::{
        ApprovalMode, CheckResult, ReviewVerdict, TaskContract, WorkflowCompletion, WorkflowStep,
    };

    fn sample_workflow() -> WorkflowDefinition {
        WorkflowDefinition {
            id: "feature-development".to_string(),
            version: "1.0.0".to_string(),
            title: None,
            description: None,
            steps: vec![WorkflowStep {
                id: "plan".to_string(),
                skill: "architect".to_string(),
                role: Some("architect".to_string()),
                approval: ApprovalMode::Required,
                read_only: true,
            }],
            completion: WorkflowCompletion {
                require: vec![
                    CompletionRequirement::PlanApproved,
                    CompletionRequirement::TestsPassed,
                    CompletionRequirement::ReviewCompleted,
                    CompletionRequirement::EvidenceRecorded,
                ],
            },
        }
    }

    fn sample_run() -> TaskRun {
        TaskRun::new(TaskContract {
            task_id: "TASK-001".to_string(),
            project_id: "demo".to_string(),
            workflow_id: Some("feature-development".to_string()),
            title: "Add upload".to_string(),
            objective: "Allow MP4 uploads".to_string(),
            pinned_commit_sha: None,
            constraints: vec![],
            acceptance_criteria: vec!["Uploads work".to_string()],
            verification: vec!["unit_tests".to_string()],
        })
    }

    #[test]
    fn forbids_jumping_testing_to_completed() {
        let wf = sample_workflow();
        let mut run = sample_run();
        WorkflowEngine::transition(&mut run, TaskState::Planning, &wf, None).unwrap();
        WorkflowEngine::transition(&mut run, TaskState::WaitingApproval, &wf, None).unwrap();
        WorkflowEngine::approve_plan(&mut run);
        WorkflowEngine::transition(&mut run, TaskState::Implementing, &wf, None).unwrap();
        WorkflowEngine::transition(&mut run, TaskState::Testing, &wf, None).unwrap();

        // Direct jump TESTING -> COMPLETED must be rejected!
        let err = WorkflowEngine::transition(&mut run, TaskState::Completed, &wf, None).unwrap_err();
        assert_eq!(
            err,
            WorkflowError::InvalidTransition {
                from: TaskState::Testing,
                to: TaskState::Completed
            }
        );
    }

    #[test]
    fn completes_only_with_full_evidence() {
        let wf = sample_workflow();
        let mut run = sample_run();
        WorkflowEngine::transition(&mut run, TaskState::Planning, &wf, None).unwrap();
        WorkflowEngine::transition(&mut run, TaskState::WaitingApproval, &wf, None).unwrap();
        WorkflowEngine::approve_plan(&mut run);
        WorkflowEngine::transition(&mut run, TaskState::Implementing, &wf, None).unwrap();
        WorkflowEngine::transition(&mut run, TaskState::Testing, &wf, None).unwrap();
        WorkflowEngine::transition(&mut run, TaskState::Reviewing, &wf, None).unwrap();
        WorkflowEngine::transition(&mut run, TaskState::Verifying, &wf, None).unwrap();

        let evidence = EvidenceReport {
            task_id: "TASK-001".to_string(),
            generated_at: Utc::now(),
            tests_passed: true,
            lint_passed: true,
            review_verdict: Some(ReviewVerdict::Approved),
            checks: vec![CheckResult {
                name: "unit-tests".to_string(),
                command: "cargo test".to_string(),
                exit_code: 0,
                passed: true,
                duration_ms: 420,
                output_excerpt: "ok".to_string(),
            }],
            notes: vec![],
        };

        WorkflowEngine::transition(&mut run, TaskState::Completed, &wf, Some(&evidence)).unwrap();
        assert_eq!(run.state, TaskState::Completed);
    }
}
