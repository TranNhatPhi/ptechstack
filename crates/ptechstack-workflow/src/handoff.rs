use chrono::{DateTime, Utc};
use ptechstack_core::{estimate_tokens, EvidenceReport, TaskRun, TaskState};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Typed, token-bounded cross-AI handoff packet (goal, pinned commit SHA, check results, next action)
/// designed for on-demand MCP retrieval and zero-transcript switching across Claude, Gemini, Codex, Cursor, etc.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HandoffPacket {
    pub task_id: String,
    pub title: String,
    pub state: TaskState,
    pub from_provider: String,
    pub to_provider: String,
    pub pinned_commit_sha: Option<String>,
    pub current_branch: Option<String>,
    pub objective: String,
    pub constraints: Vec<String>,
    pub acceptance_criteria: Vec<String>,
    pub changed_files_summary: Option<String>,
    pub tests_passed: Option<bool>,
    pub review_verdict: Option<String>,
    pub next_action: String,
    pub estimated_tokens: usize,
    pub generated_at: DateTime<Utc>,
}

pub fn detect_git_head_sha(project_root: &Path) -> Option<String> {
    let out = Command::new("git")
        .current_dir(project_root)
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if sha.is_empty() {
        None
    } else {
        Some(sha)
    }
}

pub fn detect_git_branch(project_root: &Path) -> Option<String> {
    let out = Command::new("git")
        .current_dir(project_root)
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let branch = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if branch.is_empty() {
        None
    } else {
        Some(branch)
    }
}

fn collect_diff_stat(project_root: &Path) -> Option<String> {
    let out = Command::new("git")
        .current_dir(project_root)
        .args(["diff", "--stat"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let stat = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if stat.is_empty() {
        None
    } else {
        Some(stat)
    }
}

fn derive_next_action(run: &TaskRun, evidence: Option<&EvidenceReport>) -> String {
    match run.state {
        TaskState::Created => "Run feature-planning and draft implementation plan.".to_string(),
        TaskState::Planning => "Finalize architecture plan and transition to WAITING_APPROVAL.".to_string(),
        TaskState::WaitingApproval => format!(
            "Await human plan approval (`ptechstack task approve --id {}`).",
            run.contract.task_id
        ),
        TaskState::Implementing => {
            "Implement scoped changes with unit tests, then advance to TESTING.".to_string()
        }
        TaskState::Testing => format!(
            "Run objective verification checks (`ptechstack verify --task {} --cmd \"tests=...\"`).",
            run.contract.task_id
        ),
        TaskState::Reviewing => {
            "Perform independent read-only code review and record review verdict.".to_string()
        }
        TaskState::Verifying => {
            if evidence.is_some_and(|e| e.tests_passed) {
                format!(
                    "Verification passed — advance task to COMPLETED (`ptechstack task advance --id {} --to completed`).",
                    run.contract.task_id
                )
            } else {
                format!(
                    "Missing passing evidence — run `ptechstack verify --task {} --cmd ...`.",
                    run.contract.task_id
                )
            }
        }
        TaskState::NeedsRevision => {
            "Address review feedback, re-run verification checks, and request re-review.".to_string()
        }
        TaskState::Completed => "Task is completed with recorded evidence.".to_string(),
        TaskState::Blocked | TaskState::Failed => {
            "Inspect failure/blocker events and resolve before resuming.".to_string()
        }
        TaskState::Paused => "Resume task from previous state when ready.".to_string(),
        TaskState::Cancelled => "Task was cancelled.".to_string(),
    }
}

pub fn build_handoff_packet(
    project_root: &Path,
    run: &TaskRun,
    evidence: Option<&EvidenceReport>,
    from_provider: &str,
    to_provider: &str,
    max_tokens: usize,
) -> HandoffPacket {
    let pinned_commit_sha = run
        .contract
        .pinned_commit_sha
        .clone()
        .or_else(|| detect_git_head_sha(project_root));
    let current_branch = detect_git_branch(project_root);
    let mut changed_files_summary = collect_diff_stat(project_root);

    let tests_passed = evidence.map(|e| e.tests_passed);
    let review_verdict = evidence
        .and_then(|e| e.review_verdict)
        .map(|v| format!("{v:?}").to_lowercase());
    let next_action = derive_next_action(run, evidence);

    let mut packet = HandoffPacket {
        task_id: run.contract.task_id.clone(),
        title: run.contract.title.clone(),
        state: run.state,
        from_provider: from_provider.to_string(),
        to_provider: to_provider.to_string(),
        pinned_commit_sha,
        current_branch,
        objective: run.contract.objective.clone(),
        constraints: run.contract.constraints.clone(),
        acceptance_criteria: run.contract.acceptance_criteria.clone(),
        changed_files_summary: changed_files_summary.clone(),
        tests_passed,
        review_verdict,
        next_action,
        estimated_tokens: 0,
        generated_at: Utc::now(),
    };

    // Enforce strict max_tokens ceiling by trimming diff summary if needed.
    let rendered = render_handoff_markdown(&packet);
    let est = estimate_tokens(&rendered);
    if est > max_tokens {
        if let Some(diff) = changed_files_summary.take() {
            let max_chars = max_tokens.saturating_mul(2).max(160);
            let trimmed: String = diff.chars().take(max_chars).collect();
            packet.changed_files_summary = Some(format!("{trimmed}\n... [truncated to token budget]"));
        }
    }
    packet.estimated_tokens = estimate_tokens(&render_handoff_markdown(&packet));
    packet
}

pub fn render_handoff_markdown(packet: &HandoffPacket) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "# Handoff Packet: {} — {}\n\n",
        packet.task_id, packet.title
    ));
    out.push_str(&format!(
        "- **Route**: `{}` → `{}`\n",
        packet.from_provider, packet.to_provider
    ));
    out.push_str(&format!("- **State**: `{:?}`\n", packet.state));
    if let Some(sha) = &packet.pinned_commit_sha {
        out.push_str(&format!("- **Pinned Commit SHA**: `{sha}`\n"));
    }
    if let Some(branch) = &packet.current_branch {
        out.push_str(&format!("- **Git Branch**: `{branch}`\n"));
    }
    out.push_str(&format!(
        "- **Verification**: tests_passed=`{}`, review=`{}`\n",
        packet
            .tests_passed
            .map(|b| b.to_string())
            .unwrap_or_else(|| "pending".to_string()),
        packet
            .review_verdict
            .as_deref()
            .unwrap_or("pending")
    ));
    out.push_str(&format!("- **Next Action**: {}\n\n", packet.next_action));
    out.push_str(&format!("## Objective\n{}\n", packet.objective));

    if !packet.constraints.is_empty() {
        out.push_str("\n## Constraints\n");
        for c in &packet.constraints {
            out.push_str(&format!("- {c}\n"));
        }
    }
    if !packet.acceptance_criteria.is_empty() {
        out.push_str("\n## Acceptance Criteria\n");
        for ac in &packet.acceptance_criteria {
            out.push_str(&format!("- [ ] {ac}\n"));
        }
    }
    if let Some(diff) = &packet.changed_files_summary {
        out.push_str(&format!("\n## Changed Files\n```text\n{diff}\n```\n"));
    }
    out
}

pub fn save_handoff_packet(
    project_root: &Path,
    packet: &HandoffPacket,
) -> io::Result<(PathBuf, PathBuf)> {
    let runs_dir = project_root.join(".ptechstack").join("runs");
    fs::create_dir_all(&runs_dir)?;
    let json_path = runs_dir.join(format!("{}-handoff.json", packet.task_id));
    let md_path = runs_dir.join(format!("{}-handoff.md", packet.task_id));
    let json_body = serde_json::to_string_pretty(packet)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(&json_path, json_body)?;
    fs::write(&md_path, render_handoff_markdown(packet))?;
    Ok((json_path, md_path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ptechstack_core::{ReviewVerdict, TaskContract};
    use tempfile::tempdir;

    #[test]
    fn builds_typed_handoff_packet_with_pinned_commit_sha_and_persists_files() {
        let tmp = tempdir().unwrap();
        let mut run = TaskRun::new(TaskContract {
            task_id: "TASK-HANDOFF-1".to_string(),
            project_id: "demo".to_string(),
            workflow_id: Some("feature-development".to_string()),
            title: "Cross-AI handoff".to_string(),
            objective: "Hand off implementation from Claude Code to Gemini CLI for read-only review"
                .to_string(),
            pinned_commit_sha: Some("deadbeef1234567890abcdef".to_string()),
            constraints: vec!["Reviewer must remain read-only".to_string()],
            acceptance_criteria: vec!["All unit tests pass".to_string()],
            verification: vec!["cargo test".to_string()],
        });
        run.state = TaskState::Reviewing;

        let ev = EvidenceReport {
            task_id: "TASK-HANDOFF-1".to_string(),
            generated_at: Utc::now(),
            tests_passed: true,
            lint_passed: true,
            review_verdict: Some(ReviewVerdict::Approved),
            checks: vec![],
            notes: vec![],
        };

        let packet = build_handoff_packet(
            tmp.path(),
            &run,
            Some(&ev),
            "claude-code",
            "gemini-cli",
            2000,
        );
        assert_eq!(
            packet.pinned_commit_sha.as_deref(),
            Some("deadbeef1234567890abcdef")
        );
        assert_eq!(packet.tests_passed, Some(true));
        assert_eq!(packet.review_verdict.as_deref(), Some("approved"));
        assert!(packet.estimated_tokens > 0 && packet.estimated_tokens <= 2000);

        let (json_path, md_path) = save_handoff_packet(tmp.path(), &packet).unwrap();
        assert!(json_path.is_file());
        assert!(md_path.is_file());
        let md = fs::read_to_string(md_path).unwrap();
        assert!(md.contains("deadbeef1234567890abcdef"));
        assert!(md.contains("`claude-code` → `gemini-cli`"));
    }
}
