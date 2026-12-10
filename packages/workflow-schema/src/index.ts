export type ApprovalMode = "none" | "optional" | "required";

export type CompletionRequirement =
  | "tests_passed"
  | "review_completed"
  | "evidence_recorded"
  | "plan_approved"
  | "reproduction_confirmed"
  | "lint_passed";

export interface WorkflowStep {
  id: string;
  skill: string;
  role?: string;
  approval?: ApprovalMode;
  read_only?: boolean;
}

export interface WorkflowDefinition {
  id: string;
  version: string;
  title?: string;
  description?: string;
  steps: WorkflowStep[];
  completion: {
    require: CompletionRequirement[];
  };
}

export type TaskState =
  | "CREATED"
  | "PLANNING"
  | "WAITING_APPROVAL"
  | "IMPLEMENTING"
  | "TESTING"
  | "REVIEWING"
  | "VERIFYING"
  | "COMPLETED"
  | "BLOCKED"
  | "FAILED"
  | "CANCELLED"
  | "NEEDS_REVISION"
  | "PAUSED";

export interface TaskContract {
  task_id: string;
  project_id: string;
  workflow_id?: string;
  title: string;
  objective: string;
  constraints: string[];
  acceptance_criteria: string[];
  verification: string[];
}
