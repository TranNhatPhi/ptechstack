use chrono::{DateTime, Utc};
use ptechstack_registry::Registry;
use ptechstack_workflow::{BudgetAnalyzer, TaskStore};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DimensionScore {
    pub name: String,
    pub score: u32,
    pub max_score: u32,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvaluationReport {
    pub id: String,
    pub generated_at: DateTime<Utc>,
    pub total_score: u32,
    pub max_score: u32,
    pub grade: String,
    pub dimensions: Vec<DimensionScore>,
    pub recommendations: Vec<String>,
}

pub struct EvaluationEngine;

impl EvaluationEngine {
    /// Evaluates a Ptechstack workspace across 4 objective dimensions (100 points total):
    /// 1. Token Efficiency (30)
    /// 2. Verification & Evidence Completeness (30)
    /// 3. Policy & Security Hygiene (20)
    /// 4. Cross-AI Adapter Parity (20)
    pub fn evaluate_workspace(
        project_root: &Path,
        registry: &Registry,
        task_id: Option<&str>,
    ) -> EvaluationReport {
        let mut dimensions = Vec::new();
        let mut recommendations = Vec::new();

        // 1. Token Efficiency (30 pts)
        let budget = BudgetAnalyzer::analyze(project_root, 800);
        let token_score = if budget.always_on_files.is_empty() {
            recommendations.push(
                "Run `ptechstack sync --compact` to generate Progressive Disclosure adapter indexes."
                    .to_string(),
            );
            10
        } else if budget.warnings.is_empty() && budget.estimated_savings_percent >= 70.0 {
            30
        } else if budget.warnings.is_empty() {
            24
        } else {
            recommendations.push(
                "One or more always-on rule files exceed 800 tokens; re-run `ptechstack sync --compact`."
                    .to_string(),
            );
            15
        };
        dimensions.push(DimensionScore {
            name: "token_efficiency".to_string(),
            score: token_score,
            max_score: 30,
            summary: format!(
                "Always-on avg ~{} tokens/turn ({:.1}% saved vs monolithic baseline)",
                budget.average_always_on_tokens, budget.estimated_savings_percent
            ),
        });

        // 2. Evidence & Verification Completeness (30 pts)
        let store = TaskStore::new(project_root);
        let evidence_score = if let Some(tid) = task_id {
            match store.load_evidence(tid) {
                Ok(Some(ev)) => {
                    let mut pts = 0;
                    if ev.tests_passed {
                        pts += 15;
                    } else {
                        recommendations
                            .push(format!("Task '{tid}' does not have passing test evidence."));
                    }
                    if ev.is_review_approved() {
                        pts += 10;
                    } else {
                        recommendations.push(format!(
                            "Task '{tid}' is missing an approved independent review verdict."
                        ));
                    }
                    if ev.has_recorded_evidence() {
                        pts += 5;
                    }
                    pts
                }
                _ => {
                    recommendations.push(format!(
                        "No evidence report found for task '{tid}'. Run `ptechstack verify --task {tid} --cmd ...`."
                    ));
                    0
                }
            }
        } else {
            let runs = store.list().unwrap_or_default();
            if runs.is_empty() {
                // Workspace-level baseline check when no active tasks exist yet: verify workflow gates exist
                let all_gated = !registry.workflows.is_empty()
                    && registry
                        .workflows
                        .values()
                        .all(|w| !w.completion.require.is_empty());
                if all_gated {
                    30
                } else {
                    recommendations.push(
                        "Ensure every workflow declares at least one `completion.require` gate."
                            .to_string(),
                    );
                    15
                }
            } else {
                let mut verified_count = 0usize;
                for run in &runs {
                    if let Ok(Some(ev)) = store.load_evidence(&run.contract.task_id) {
                        if ev.tests_passed && ev.has_recorded_evidence() {
                            verified_count += 1;
                        }
                    }
                }
                let ratio = (verified_count as f64) / (runs.len() as f64);
                let pts = (ratio * 30.0).round() as u32;
                if pts < 30 {
                    recommendations.push(
                        "Some tracked tasks lack recorded passing verification evidence."
                            .to_string(),
                    );
                }
                pts
            }
        };
        dimensions.push(DimensionScore {
            name: "verification_evidence".to_string(),
            score: evidence_score,
            max_score: 30,
            summary: match task_id {
                Some(tid) => format!("Evaluated objective evidence for task '{tid}'"),
                None => "Evaluated workflow completion gates & task evidence coverage".to_string(),
            },
        });

        // 3. Policy & Security Hygiene (20 pts)
        let mut policy_score = 0u32;
        if !registry.policies.is_empty() {
            policy_score += 8;
            let strict_safety = registry.policies.values().all(|p| {
                p.rules.forbid_secrets_in_project_files
                    && p.rules.require_read_only_for_reviewers
                    && !p.rules.allow_auto_deploy_production
                    && !p.rules.allow_auto_merge_pr
            });
            if strict_safety {
                policy_score += 12;
            } else {
                policy_score += 6;
                recommendations.push(
                    "Tighten policy rules: disable auto_deploy_production/auto_merge_pr and enforce read-only reviewers."
                        .to_string(),
                );
            }
        } else {
            recommendations.push(
                "No safety policy loaded in registry. Install the core registry or add policies/default-safety.yaml."
                    .to_string(),
            );
        }
        dimensions.push(DimensionScore {
            name: "policy_security_hygiene".to_string(),
            score: policy_score,
            max_score: 20,
            summary: format!("{} safety policy definition(s) enforced", registry.policies.len()),
        });

        // 4. Cross-AI Adapter Parity (20 pts across all 7 supported AI platforms)
        let adapter_files = [
            "CLAUDE.md",
            "GEMINI.md",
            "AGENTS.md",
            ".ptechstack/chatgpt/PROJECT_INSTRUCTIONS.md",
            ".cursor/rules/ptechstack-core.mdc",
            ".github/copilot-instructions.md",
            ".windsurf/rules/ptechstack-core.md",
        ];
        let total_adapters = adapter_files.len();
        let synced_count = adapter_files
            .iter()
            .filter(|rel| project_root.join(rel).is_file())
            .count();
        let parity_score = if synced_count >= total_adapters {
            20
        } else {
            ((synced_count as u32) * 20) / (total_adapters as u32)
        };
        if synced_count < total_adapters {
            recommendations.push(format!(
                "Only {synced_count}/{total_adapters} AI adapters synced. Run `ptechstack sync --compact` for full Claude/Gemini/Codex/ChatGPT/Cursor/Copilot/Windsurf parity."
            ));
        }
        dimensions.push(DimensionScore {
            name: "cross_ai_parity".to_string(),
            score: parity_score,
            max_score: 20,
            summary: format!("{synced_count}/{total_adapters} AI adapter outputs present and aligned"),
        });

        let total_score: u32 = dimensions.iter().map(|d| d.score).sum();
        let grade = match total_score {
            90..=100 => "A",
            80..=89 => "B",
            70..=79 => "C",
            60..=69 => "D",
            _ => "F",
        }
        .to_string();

        let now = Utc::now();
        let id = format!(
            "EVAL-{}",
            task_id.unwrap_or(&now.format("%Y%m%d-%H%M%S").to_string())
        );

        EvaluationReport {
            id,
            generated_at: now,
            total_score,
            max_score: 100,
            grade,
            dimensions,
            recommendations,
        }
    }

    pub fn save_report(project_root: &Path, report: &EvaluationReport) -> std::io::Result<PathBuf> {
        let dir = project_root.join(".ptechstack").join("evaluations");
        fs::create_dir_all(&dir)?;
        let out = dir.join(format!("{}.json", report.id));
        let json = serde_json::to_string_pretty(report)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(&out, json)?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ptechstack_core::{
        ApprovalMode, CompletionRequirement, PolicyDefinition, PolicyRules, WorkflowCompletion,
        WorkflowDefinition, WorkflowStep,
    };
    use tempfile::tempdir;

    #[test]
    fn scores_grade_a_on_well_configured_workspace() {
        let tmp = tempdir().unwrap();
        fs::write(tmp.path().join("CLAUDE.md"), "# Compact\n- code-review\n").unwrap();
        fs::write(tmp.path().join("GEMINI.md"), "# Compact\n- code-review\n").unwrap();
        fs::write(tmp.path().join("AGENTS.md"), "# Compact\n- code-review\n").unwrap();
        let chatgpt_dir = tmp.path().join(".ptechstack").join("chatgpt");
        fs::create_dir_all(&chatgpt_dir).unwrap();
        fs::write(chatgpt_dir.join("PROJECT_INSTRUCTIONS.md"), "# Compact\n").unwrap();
        let cursor_dir = tmp.path().join(".cursor").join("rules");
        fs::create_dir_all(&cursor_dir).unwrap();
        fs::write(cursor_dir.join("ptechstack-core.mdc"), "# Compact\n").unwrap();
        let gh_dir = tmp.path().join(".github");
        fs::create_dir_all(&gh_dir).unwrap();
        fs::write(gh_dir.join("copilot-instructions.md"), "# Compact\n").unwrap();
        let ws_dir = tmp.path().join(".windsurf").join("rules");
        fs::create_dir_all(&ws_dir).unwrap();
        fs::write(ws_dir.join("ptechstack-core.md"), "# Compact\n").unwrap();

        let skill_dir = tmp.path().join("registry").join("skills").join("code-review");
        fs::create_dir_all(&skill_dir).unwrap();
        fs::write(skill_dir.join("SKILL.md"), "Detailed review rules ".repeat(100)).unwrap();

        let mut reg = Registry::default();
        reg.policies.insert(
            "default-safety".to_string(),
            PolicyDefinition {
                id: "default-safety".to_string(),
                version: "1.0.0".to_string(),
                description: None,
                rules: PolicyRules::default(),
                protected_paths: vec![],
                denied_command_patterns: vec![],
            },
        );
        reg.workflows.insert(
            "feature-development".to_string(),
            WorkflowDefinition {
                id: "feature-development".to_string(),
                version: "1.0.0".to_string(),
                title: None,
                description: None,
                steps: vec![WorkflowStep {
                    id: "review".to_string(),
                    skill: "code-review".to_string(),
                    role: Some("reviewer".to_string()),
                    approval: ApprovalMode::None,
                    read_only: true,
                }],
                completion: WorkflowCompletion {
                    require: vec![CompletionRequirement::EvidenceRecorded],
                },
            },
        );

        let report = EvaluationEngine::evaluate_workspace(tmp.path(), &reg, None);
        assert_eq!(report.total_score, 100);
        assert_eq!(report.grade, "A");
        assert!(report.recommendations.is_empty());

        let saved = EvaluationEngine::save_report(tmp.path(), &report).unwrap();
        assert!(saved.is_file());
    }
}
