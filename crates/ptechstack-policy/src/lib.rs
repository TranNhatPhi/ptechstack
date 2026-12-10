pub mod rbac;

pub use rbac::{RbacAction, RbacEnforcer, RbacError, WorkspaceRole};

use ptechstack_core::{PolicyDefinition, UniversalSkill};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionKind {
    ReadFile { path: String },
    WriteFile { path: String },
    RunCommand { command: String },
    DeployProduction,
    MergePullRequest { approved: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionContext {
    pub role: String,
    pub read_only: bool,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PolicyViolation {
    #[error("Read-only role '{role}' attempted mutating action: {action}")]
    ReadOnlyViolation { role: String, action: String },

    #[error("Protected path '{path}' matched policy pattern '{pattern}'")]
    ProtectedPath { path: String, pattern: String },

    #[error("Command '{command}' matched denied pattern '{pattern}'")]
    DeniedCommand { command: String, pattern: String },

    #[error("Automatic production deployment is forbidden by policy '{policy_id}'")]
    AutoDeployForbidden { policy_id: String },

    #[error("Merging a pull request without explicit approval is forbidden by policy '{policy_id}'")]
    UnapprovedMergeForbidden { policy_id: String },
}

pub struct PolicyEngine {
    policies: Vec<PolicyDefinition>,
}

impl PolicyEngine {
    pub fn new(policies: Vec<PolicyDefinition>) -> Self {
        Self { policies }
    }

    pub fn evaluate(
        &self,
        ctx: &ExecutionContext,
        action: &ActionKind,
    ) -> Result<(), PolicyViolation> {
        // 1. Enforce read-only boundary regardless of prompt instructions.
        if ctx.read_only {
            match action {
                ActionKind::WriteFile { path } => {
                    return Err(PolicyViolation::ReadOnlyViolation {
                        role: ctx.role.clone(),
                        action: format!("write_file({path})"),
                    });
                }
                ActionKind::DeployProduction => {
                    return Err(PolicyViolation::ReadOnlyViolation {
                        role: ctx.role.clone(),
                        action: "deploy_production".to_string(),
                    });
                }
                ActionKind::MergePullRequest { .. } => {
                    return Err(PolicyViolation::ReadOnlyViolation {
                        role: ctx.role.clone(),
                        action: "merge_pull_request".to_string(),
                    });
                }
                _ => {}
            }
        }

        // 2. Enforce each loaded policy definition.
        for policy in &self.policies {
            if policy.rules.require_read_only_for_reviewers
                && ctx.role == "reviewer"
                && matches!(action, ActionKind::WriteFile { .. })
            {
                return Err(PolicyViolation::ReadOnlyViolation {
                    role: ctx.role.clone(),
                    action: "reviewer write blocked by policy".to_string(),
                });
            }

            match action {
                ActionKind::WriteFile { path } => {
                    let normalized = path.replace('\\', "/");
                    for pattern in &policy.protected_paths {
                        if path_matches_pattern(&normalized, pattern) {
                            return Err(PolicyViolation::ProtectedPath {
                                path: normalized,
                                pattern: pattern.clone(),
                            });
                        }
                    }
                }
                ActionKind::RunCommand { command } => {
                    let lower = command.to_lowercase();
                    for pattern in &policy.denied_command_patterns {
                        if lower.contains(&pattern.to_lowercase()) {
                            return Err(PolicyViolation::DeniedCommand {
                                command: command.clone(),
                                pattern: pattern.clone(),
                            });
                        }
                    }
                }
                ActionKind::DeployProduction => {
                    if !policy.rules.allow_auto_deploy_production {
                        return Err(PolicyViolation::AutoDeployForbidden {
                            policy_id: policy.id.clone(),
                        });
                    }
                }
                ActionKind::MergePullRequest { approved } => {
                    if !approved && !policy.rules.allow_auto_merge_pr {
                        return Err(PolicyViolation::UnapprovedMergeForbidden {
                            policy_id: policy.id.clone(),
                        });
                    }
                }
                ActionKind::ReadFile { .. } => {}
            }
        }

        Ok(())
    }

    /// Ensures a skill's declared read_only setting aligns with the execution context.
    pub fn context_for_skill(role: impl Into<String>, skill: &UniversalSkill) -> ExecutionContext {
        let role = role.into();
        let read_only = skill.is_read_only() || role == "reviewer";
        ExecutionContext { role, read_only }
    }
}

fn path_matches_pattern(path: &str, pattern: &str) -> bool {
    let trimmed = path.trim_start_matches("./");
    let pat = pattern.trim_start_matches("./");

    if pat == trimmed {
        return true;
    }
    if let Some(prefix) = pat.strip_suffix("/**") {
        return trimmed == prefix || trimmed.starts_with(&format!("{prefix}/"));
    }
    if let Some(suffix) = pat.strip_prefix("**/*") {
        return trimmed.ends_with(suffix);
    }
    if let Some(inner) = pat.strip_prefix("**/") {
        let file_name = trimmed.rsplit('/').next().unwrap_or(trimmed);
        if let Some(prefix) = inner.strip_suffix('*') {
            return file_name.starts_with(prefix);
        }
        return file_name == inner;
    }
    if let Some(prefix) = pat.strip_suffix('*') {
        let file_name = trimmed.rsplit('/').next().unwrap_or(trimmed);
        return trimmed.starts_with(prefix) || file_name.starts_with(prefix);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use ptechstack_core::PolicyRules;

    fn sample_policy() -> PolicyDefinition {
        PolicyDefinition {
            id: "default-safety".to_string(),
            version: "1.0.0".to_string(),
            description: None,
            rules: PolicyRules::default(),
            protected_paths: vec![
                ".env".to_string(),
                ".env.*".to_string(),
                "secrets/**".to_string(),
                "**/*.pem".to_string(),
            ],
            denied_command_patterns: vec![
                "DROP DATABASE".to_string(),
                "git push --force".to_string(),
            ],
        }
    }

    #[test]
    fn blocks_reviewer_from_writing_files() {
        let engine = PolicyEngine::new(vec![sample_policy()]);
        let ctx = ExecutionContext {
            role: "reviewer".to_string(),
            read_only: false,
        };
        let res = engine.evaluate(
            &ctx,
            &ActionKind::WriteFile {
                path: "src/main.rs".to_string(),
            },
        );
        assert!(matches!(res, Err(PolicyViolation::ReadOnlyViolation { .. })));
    }

    #[test]
    fn blocks_protected_paths_and_dangerous_commands() {
        let engine = PolicyEngine::new(vec![sample_policy()]);
        let dev = ExecutionContext {
            role: "developer".to_string(),
            read_only: false,
        };

        assert!(matches!(
            engine.evaluate(
                &dev,
                &ActionKind::WriteFile {
                    path: "secrets/prod.key".to_string()
                }
            ),
            Err(PolicyViolation::ProtectedPath { .. })
        ));

        assert!(matches!(
            engine.evaluate(
                &dev,
                &ActionKind::RunCommand {
                    command: "psql -c 'drop database prod'".to_string()
                }
            ),
            Err(PolicyViolation::DeniedCommand { .. })
        ));

        assert!(engine
            .evaluate(
                &dev,
                &ActionKind::WriteFile {
                    path: "src/lib.rs".to_string()
                }
            )
            .is_ok());
    }
}
