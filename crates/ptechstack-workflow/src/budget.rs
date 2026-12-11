use ptechstack_core::{estimate_tokens, FileTokenMetric, TaskRun, TokenBudgetReport};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct BudgetAnalyzer;

impl BudgetAnalyzer {
    /// Inspects always-on adapter rule files (CLAUDE.md, GEMINI.md, AGENTS.md) vs lazy-loaded skills
    /// to quantify token overhead and progressive disclosure savings.
    pub fn analyze(project_root: &Path, max_always_on_tokens: usize) -> TokenBudgetReport {
        let mut always_on_files = Vec::new();
        let mut warnings = Vec::new();

        for rel in [
            "CLAUDE.md",
            "GEMINI.md",
            "AGENTS.md",
            ".cursor/rules/ptechstack-core.mdc",
            ".github/copilot-instructions.md",
            ".windsurf/rules/ptechstack-core.md",
        ] {
            let path = project_root.join(rel);
            if path.is_file() {
                if let Ok(content) = fs::read_to_string(&path) {
                    let tokens = estimate_tokens(&content);
                    if tokens > max_always_on_tokens {
                        warnings.push(format!(
                            "{rel} uses ~{tokens} always-on tokens (threshold: {max_always_on_tokens}). Run `ptechstack sync --compact` to reduce per-turn token burn."
                        ));
                    }
                    always_on_files.push(FileTokenMetric {
                        path: PathBuf::from(rel),
                        category: "always_on_rules".to_string(),
                        bytes: content.len(),
                        estimated_tokens: tokens,
                    });
                }
            }
        }

        let mut lazy_skill_files = Vec::new();
        let skill_roots = [
            project_root.join(".ptechstack").join("registry").join("skills"),
            project_root.join("registry").join("skills"),
            project_root.join(".claude").join("skills"),
        ];

        for root in skill_roots {
            if !root.is_dir() {
                continue;
            }
            collect_markdown_metrics(&root, project_root, &mut lazy_skill_files);
            if !lazy_skill_files.is_empty() {
                break;
            }
        }

        let average_always_on_tokens = if always_on_files.is_empty() {
            0
        } else {
            let sum: usize = always_on_files.iter().map(|f| f.estimated_tokens).sum();
            sum / always_on_files.len()
        };

        let total_lazy_skill_tokens: usize =
            lazy_skill_files.iter().map(|f| f.estimated_tokens).sum();

        // A monolithic rules file dumps all skills + references into every single turn.
        let monolithic_baseline_tokens = average_always_on_tokens + total_lazy_skill_tokens;
        let estimated_savings_percent = if monolithic_baseline_tokens == 0 {
            0.0
        } else {
            let saved = monolithic_baseline_tokens.saturating_sub(average_always_on_tokens);
            ((saved as f64) / (monolithic_baseline_tokens as f64) * 1000.0).round() / 10.0
        };

        TokenBudgetReport {
            max_always_on_tokens,
            always_on_files,
            lazy_skill_files,
            average_always_on_tokens,
            total_lazy_skill_tokens,
            monolithic_baseline_tokens,
            estimated_savings_percent,
            warnings,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CompactContextPack {
    pub path: PathBuf,
    pub content: String,
    pub estimated_tokens: usize,
    pub truncated: bool,
}

pub struct ContextPacker;

impl ContextPacker {
    /// Builds a strictly token-bounded Markdown context packet for a task,
    /// combining Task Contract + compact git status/diff summary within `max_tokens`.
    pub fn build(
        project_root: &Path,
        run: &TaskRun,
        max_tokens: usize,
    ) -> Result<CompactContextPack, std::io::Error> {
        let mut sections = Vec::new();

        // Priority 1: Core Task Contract
        let mut header = format!(
            "# Compact Context Pack: {} — {}\n\n- **State**: {:?} | **Workflow**: {} | **Plan Approved**: {}\n- **Objective**: {}\n",
            run.contract.task_id,
            run.contract.title,
            run.state,
            run.contract
                .workflow_id
                .as_deref()
                .unwrap_or("feature-development"),
            run.plan_approved,
            run.contract.objective
        );
        if !run.contract.constraints.is_empty() {
            header.push_str("\n## Constraints\n");
            for c in &run.contract.constraints {
                header.push_str(&format!("- {c}\n"));
            }
        }
        header.push_str("\n## Acceptance Criteria\n");
        for ac in &run.contract.acceptance_criteria {
            header.push_str(&format!("- [ ] {ac}\n"));
        }
        sections.push(header);

        // Priority 2: Compact Git workspace delta (only changed file summary, never full repo dump)
        if let Some(git_summary) = collect_git_delta(project_root) {
            sections.push(format!("\n## Workspace Changes (git diff --stat)\n\n```text\n{git_summary}\n```\n"));
        }

        let mut assembled = String::new();
        let mut truncated = false;
        let char_budget = max_tokens.saturating_mul(4);

        for sec in sections {
            if estimate_tokens(&format!("{assembled}{sec}")) <= max_tokens {
                assembled.push_str(&sec);
            } else {
                let remaining_chars = char_budget.saturating_sub(assembled.chars().count());
                if remaining_chars > 64 {
                    let snippet: String = sec.chars().take(remaining_chars - 48).collect();
                    assembled.push_str(&snippet);
                    assembled.push_str("\n\n_[Truncated to stay within token budget]_\n");
                }
                truncated = true;
                break;
            }
        }

        let runs_dir = project_root.join(".ptechstack").join("runs");
        fs::create_dir_all(&runs_dir)?;
        let out_path = runs_dir.join(format!("{}-context.md", run.contract.task_id));
        fs::write(&out_path, &assembled)?;

        let estimated_tokens = estimate_tokens(&assembled);
        Ok(CompactContextPack {
            path: out_path,
            content: assembled,
            estimated_tokens,
            truncated,
        })
    }
}

fn collect_git_delta(project_root: &Path) -> Option<String> {
    let out = Command::new("git")
        .current_dir(project_root)
        .args(["diff", "--stat"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

fn collect_markdown_metrics(dir: &Path, project_root: &Path, out: &mut Vec<FileTokenMetric>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    paths.sort();

    for path in paths {
        if path.is_dir() {
            collect_markdown_metrics(&path, project_root, out);
        } else if matches!(
            path.extension().and_then(|s| s.to_str()),
            Some("md") | Some("yaml") | Some("json")
        ) {
            if let Ok(content) = fs::read_to_string(&path) {
                let rel = path.strip_prefix(project_root).unwrap_or(&path);
                out.push(FileTokenMetric {
                    path: rel.to_path_buf(),
                    category: "lazy_skill_asset".to_string(),
                    bytes: content.len(),
                    estimated_tokens: estimate_tokens(&content),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ptechstack_core::TaskContract;
    use tempfile::tempdir;

    #[test]
    fn analyzes_progressive_disclosure_token_savings() {
        let tmp = tempdir().unwrap();
        fs::write(tmp.path().join("CLAUDE.md"), "# Compact Index\n- code-review\n").unwrap();
        let skill_dir = tmp.path().join("registry").join("skills").join("code-review");
        fs::create_dir_all(&skill_dir).unwrap();
        fs::write(
            skill_dir.join("SKILL.md"),
            "Detailed review procedure ".repeat(120),
        )
        .unwrap();

        let report = BudgetAnalyzer::analyze(tmp.path(), 800);
        assert!(report.warnings.is_empty());
        assert!(report.average_always_on_tokens < 50);
        assert!(report.total_lazy_skill_tokens > 400);
        assert!(report.estimated_savings_percent > 85.0);
    }

    #[test]
    fn context_packer_respects_max_tokens_budget() {
        let tmp = tempdir().unwrap();
        let run = TaskRun::new(TaskContract {
            task_id: "TASK-BUDGET".to_string(),
            project_id: "demo".to_string(),
            workflow_id: Some("tdd-implementation".to_string()),
            title: "Optimize tokens".to_string(),
            objective: "Keep context packs strictly bounded ".repeat(80),
            pinned_commit_sha: None,
            constraints: vec!["Zero bloat".to_string()],
            acceptance_criteria: vec!["Fits inside max_tokens".to_string()],
            verification: vec!["cargo test".to_string()],
        });

        let pack = ContextPacker::build(tmp.path(), &run, 150).unwrap();
        assert!(pack.path.is_file());
        assert!(pack.truncated);
        assert!(pack.estimated_tokens <= 170);
    }
}
