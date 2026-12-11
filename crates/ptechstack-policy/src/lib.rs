pub mod rbac;

pub use rbac::{
    PrincipalKind, RbacAction, RbacEnforcer, RbacError, ResourceScope, WorkspaceRole,
};

use ptechstack_core::{PolicyDefinition, UniversalSkill};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use thiserror::Error;

/// Executables that can trivially bypass command policies via nested shells or privilege escalation.
const BLOCKED_SHELL_WRAPPERS: &[&str] = &[
    "sh",
    "bash",
    "zsh",
    "dash",
    "ksh",
    "csh",
    "tcsh",
    "fish",
    "cmd",
    "cmd.exe",
    "powershell",
    "powershell.exe",
    "pwsh",
    "pwsh.exe",
    "eval",
    "exec",
    "sudo",
    "su",
    "doas",
    "xargs",
    "env",
    "mkfs",
    "dd",
    "shutdown",
    "reboot",
];

/// Shell metacharacters / command chaining operators forbidden in policy-guarded command strings.
const FORBIDDEN_SHELL_TOKENS: &[&str] = &[";", "&&", "||", "|", "`", "$(", ">", "<", "\n", "\r"];

/// Safe read-only verification executables allowed ONLY for `ActionKind::RunReadOnlyCheck`.
const DEFAULT_READONLY_CHECK_ALLOWLIST: &[(&str, &[&str])] = &[
    ("cargo", &["test", "check", "clippy", "fmt", "--version"]),
    ("git", &["status", "diff", "log", "rev-parse", "branch"]),
    ("npm", &["test", "run"]),
    ("node", &["--check", "--version"]),
    ("pytest", &[]),
    ("go", &["test", "vet", "version"]),
    ("ptechstack", &["validate", "budget", "eval", "doctor", "adapters", "marketplace", "--version"]),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionKind {
    ReadFile { path: String },
    WriteFile { path: String },
    RunCommand { command: String },
    /// Strictly allowlisted read-only verification command (e.g. `cargo test`, `git diff`)
    /// permitted for read-only reviewers without opening arbitrary `RunCommand`.
    RunReadOnlyCheck { command: String },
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
    #[error("Read-only role '{role}' attempted mutating or unpermitted action: {action}")]
    ReadOnlyViolation { role: String, action: String },

    #[error("Protected path '{path}' matched policy pattern '{pattern}'")]
    ProtectedPath { path: String, pattern: String },

    #[error("Path '{path}' escapes workspace root or contains forbidden traversal/symlink: {reason}")]
    PathTraversal { path: String, reason: String },

    #[error("Command '{command}' rejected by policy: {pattern}")]
    DeniedCommand { command: String, pattern: String },

    #[error("Automatic production deployment is forbidden by policy '{policy_id}'")]
    AutoDeployForbidden { policy_id: String },

    #[error("Merging a pull request without explicit approval is forbidden by policy '{policy_id}'")]
    UnapprovedMergeForbidden { policy_id: String },
}

pub struct PolicyEngine {
    policies: Vec<PolicyDefinition>,
    /// Optional strict executable allowlist (e.g. ["cargo", "npm", "pytest", "git", "echo"]).
    /// When set, ONLY commands whose parsed executable basename is in this list may run.
    command_allowlist: Option<BTreeSet<String>>,
}

impl PolicyEngine {
    pub fn new(policies: Vec<PolicyDefinition>) -> Self {
        Self {
            policies,
            command_allowlist: None,
        }
    }

    /// Configures a strict executable allowlist (recommended for production workers & CI agents).
    pub fn with_command_allowlist<I, S>(mut self, allowed_executables: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let set = allowed_executables
            .into_iter()
            .map(|s| s.into().trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        self.command_allowlist = Some(set);
        self
    }

    pub fn evaluate(
        &self,
        ctx: &ExecutionContext,
        action: &ActionKind,
    ) -> Result<(), PolicyViolation> {
        self.evaluate_internal(None, ctx, action)
    }

    /// Evaluates an action anchored to a real filesystem `project_root`, performing canonicalization
    /// and symlink containment checks to prevent symlink escapes and path traversal.
    pub fn evaluate_in_workspace(
        &self,
        project_root: &Path,
        ctx: &ExecutionContext,
        action: &ActionKind,
    ) -> Result<(), PolicyViolation> {
        self.evaluate_internal(Some(project_root), ctx, action)
    }

    fn evaluate_internal(
        &self,
        project_root: Option<&Path>,
        ctx: &ExecutionContext,
        action: &ActionKind,
    ) -> Result<(), PolicyViolation> {
        let effective_read_only = ctx.read_only
            || (ctx.role == "reviewer"
                && self
                    .policies
                    .iter()
                    .any(|p| p.rules.require_read_only_for_reviewers));

        // 1. Enforce strict read-only boundary regardless of prompt instructions.
        // P0 Fix: Read-only roles CANNOT execute arbitrary `RunCommand`!
        if effective_read_only {
            match action {
                ActionKind::WriteFile { path } => {
                    return Err(PolicyViolation::ReadOnlyViolation {
                        role: ctx.role.clone(),
                        action: format!("write_file({path})"),
                    });
                }
                ActionKind::RunCommand { command } => {
                    return Err(PolicyViolation::ReadOnlyViolation {
                        role: ctx.role.clone(),
                        action: format!("run_command({command})"),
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
                ActionKind::ReadFile { .. } | ActionKind::RunReadOnlyCheck { .. } => {}
            }
        }

        // 2. Structural path & command validation (independent of individual policy lists).
        match action {
            ActionKind::ReadFile { path } | ActionKind::WriteFile { path } => {
                let checked_paths = validate_and_resolve_path(path, project_root)?;
                if matches!(action, ActionKind::WriteFile { .. }) {
                    for policy in &self.policies {
                        for candidate in &checked_paths {
                            for pattern in &policy.protected_paths {
                                if path_matches_pattern(candidate, pattern) {
                                    return Err(PolicyViolation::ProtectedPath {
                                        path: candidate.clone(),
                                        pattern: pattern.clone(),
                                    });
                                }
                            }
                        }
                    }
                }
            }
            ActionKind::RunCommand { command } => {
                self.validate_command(command, false)?;
            }
            ActionKind::RunReadOnlyCheck { command } => {
                self.validate_command(command, true)?;
            }
            ActionKind::DeployProduction => {
                for policy in &self.policies {
                    if !policy.rules.allow_auto_deploy_production {
                        return Err(PolicyViolation::AutoDeployForbidden {
                            policy_id: policy.id.clone(),
                        });
                    }
                }
            }
            ActionKind::MergePullRequest { approved } => {
                for policy in &self.policies {
                    if !approved && !policy.rules.allow_auto_merge_pr {
                        return Err(PolicyViolation::UnapprovedMergeForbidden {
                            policy_id: policy.id.clone(),
                        });
                    }
                }
            }
        }

        Ok(())
    }

    fn validate_command(&self, command: &str, read_only_check: bool) -> Result<(), PolicyViolation> {
        let trimmed = command.trim();
        if trimmed.is_empty() {
            return Err(PolicyViolation::DeniedCommand {
                command: command.to_string(),
                pattern: "empty command".to_string(),
            });
        }

        // P0 Fix: Reject all shell chaining, pipes, redirections, and subshell expansions.
        for bad_tok in FORBIDDEN_SHELL_TOKENS {
            if trimmed.contains(bad_tok) {
                return Err(PolicyViolation::DeniedCommand {
                    command: command.to_string(),
                    pattern: format!("forbidden shell metacharacter '{bad_tok}'"),
                });
            }
        }

        let tokens = parse_command_tokens(trimmed).map_err(|reason| PolicyViolation::DeniedCommand {
            command: command.to_string(),
            pattern: reason,
        })?;
        let raw_exe = tokens.first().map(String::as_str).unwrap_or("");
        let exe = executable_basename(raw_exe);

        // P0 Fix: Block shell wrappers & privilege escalation binaries (`sh -c`, `bash`, `powershell`, `sudo`, etc.).
        if BLOCKED_SHELL_WRAPPERS.contains(&exe.as_str()) {
            return Err(PolicyViolation::DeniedCommand {
                command: command.to_string(),
                pattern: format!("blocked shell wrapper or privileged binary '{exe}'"),
            });
        }

        // Block destructive filesystem or force-push invocations via structured argument analysis.
        if exe == "rm"
            && tokens.iter().skip(1).any(|arg| {
                arg == "-r"
                    || arg == "-rf"
                    || arg == "-fr"
                    || arg == "--recursive"
                    || (arg.starts_with('-') && arg.contains('r'))
            })
        {
            return Err(PolicyViolation::DeniedCommand {
                command: command.to_string(),
                pattern: "recursive rm is forbidden".to_string(),
            });
        }

        if exe == "git"
            && tokens.get(1).map(|s| s.to_lowercase()).as_deref() == Some("push")
            && tokens
                .iter()
                .skip(2)
                .any(|a| a == "--force" || a == "-f" || a.starts_with("--force-with-lease"))
        {
            return Err(PolicyViolation::DeniedCommand {
                command: command.to_string(),
                pattern: "git push --force".to_string(),
            });
        }

        // Enforce strict allowlist for read-only verification checks.
        if read_only_check {
            let allowed = DEFAULT_READONLY_CHECK_ALLOWLIST.iter().any(|(prog, subs)| {
                if exe != *prog {
                    return false;
                }
                if subs.is_empty() {
                    return true;
                }
                tokens
                    .get(1)
                    .map(|s| s.to_lowercase())
                    .is_some_and(|sub| subs.contains(&sub.as_str()))
            });
            if !allowed {
                return Err(PolicyViolation::DeniedCommand {
                    command: command.to_string(),
                    pattern: format!("executable '{exe}' is not in the read-only check allowlist"),
                });
            }
        }

        // Enforce optional strict command allowlist for developer/worker execution.
        if let Some(allowlist) = &self.command_allowlist {
            if !allowlist.contains(&exe) {
                return Err(PolicyViolation::DeniedCommand {
                    command: command.to_string(),
                    pattern: format!("executable '{exe}' is not in configured command allowlist"),
                });
            }
        }

        // Enforce policy-defined denied patterns (case-insensitive) as defense-in-depth.
        let lower = trimmed.to_lowercase();
        for policy in &self.policies {
            for pattern in &policy.denied_command_patterns {
                if lower.contains(&pattern.to_lowercase()) {
                    return Err(PolicyViolation::DeniedCommand {
                        command: command.to_string(),
                        pattern: pattern.clone(),
                    });
                }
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

/// Tokenizes a command line into `[executable, arg1, arg2, ...]` without invoking a shell.
pub fn parse_command_tokens(input: &str) -> Result<Vec<String>, String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '\'' if !in_double => {
                in_single = !in_single;
            }
            '"' if !in_single => {
                in_double = !in_double;
            }
            '\\' if in_double => {
                if let Some(next) = chars.next() {
                    current.push(next);
                }
            }
            c if c.is_whitespace() && !in_single && !in_double => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }

    if in_single || in_double {
        return Err("unclosed quote in command".to_string());
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    if tokens.is_empty() {
        return Err("empty command".to_string());
    }
    Ok(tokens)
}

fn executable_basename(raw_exe: &str) -> String {
    let normalized = raw_exe.replace('\\', "/");
    normalized
        .rsplit('/')
        .next()
        .unwrap_or(&normalized)
        .trim()
        .to_lowercase()
}

fn validate_and_resolve_path(
    raw_path: &str,
    project_root: Option<&Path>,
) -> Result<Vec<String>, PolicyViolation> {
    if raw_path.contains('\0') {
        return Err(PolicyViolation::PathTraversal {
            path: raw_path.to_string(),
            reason: "contains null byte".to_string(),
        });
    }

    let normalized = raw_path.replace('\\', "/");
    let rel_path = Path::new(&normalized);

    // Reject path traversal (`..`) and absolute paths unless anchored and verified inside project_root.
    for comp in rel_path.components() {
        if matches!(comp, Component::ParentDir) {
            return Err(PolicyViolation::PathTraversal {
                path: raw_path.to_string(),
                reason: "parent directory traversal ('..') is forbidden".to_string(),
            });
        }
    }

    let mut candidate_rel_paths = vec![normalized.clone()];

    if let Some(root) = project_root {
        let canonical_root = fs::canonicalize(root).map_err(|e| PolicyViolation::PathTraversal {
            path: raw_path.to_string(),
            reason: format!("cannot canonicalize workspace root: {e}"),
        })?;

        let joined = if rel_path.is_absolute() {
            PathBuf::from(raw_path)
        } else {
            root.join(rel_path)
        };

        let resolved = canonicalize_with_nonexistent_tail(&joined).map_err(|reason| {
            PolicyViolation::PathTraversal {
                path: raw_path.to_string(),
                reason,
            }
        })?;

        if !resolved.starts_with(&canonical_root) {
            return Err(PolicyViolation::PathTraversal {
                path: raw_path.to_string(),
                reason: format!(
                    "resolved path '{}' escapes workspace root '{}' (possible symlink escape)",
                    resolved.display(),
                    canonical_root.display()
                ),
            });
        }

        if let Ok(stripped) = resolved.strip_prefix(&canonical_root) {
            let canon_rel = stripped.to_string_lossy().replace('\\', "/");
            if !canon_rel.is_empty() && !candidate_rel_paths.contains(&canon_rel) {
                candidate_rel_paths.push(canon_rel);
            }
        }
    } else if rel_path.is_absolute() {
        return Err(PolicyViolation::PathTraversal {
            path: raw_path.to_string(),
            reason: "absolute paths are forbidden without verified workspace containment".to_string(),
        });
    }

    Ok(candidate_rel_paths)
}

/// Canonicalizes `target` if it exists; otherwise canonicalizes its nearest existing ancestor
/// and appends the remaining relative tail, catching symlink escapes even for newly created files.
fn canonicalize_with_nonexistent_tail(target: &Path) -> Result<PathBuf, String> {
    if target.exists() {
        return fs::canonicalize(target).map_err(|e| format!("canonicalize failed: {e}"));
    }

    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    let mut cursor = target;
    while !cursor.exists() {
        let name = cursor
            .file_name()
            .ok_or_else(|| "path has no existing ancestor inside workspace".to_string())?;
        tail.push(name.to_os_string());
        cursor = cursor
            .parent()
            .ok_or_else(|| "path escaped filesystem root".to_string())?;
    }

    let mut base = fs::canonicalize(cursor).map_err(|e| format!("canonicalize ancestor failed: {e}"))?;
    for part in tail.into_iter().rev() {
        base.push(part);
    }
    Ok(base)
}

fn path_matches_pattern(path: &str, pattern: &str) -> bool {
    let trimmed = path.trim_start_matches("./").to_lowercase();
    let pat = pattern.trim_start_matches("./").to_lowercase();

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
        let file_name = trimmed.rsplit('/').next().unwrap_or(&trimmed);
        if let Some(prefix) = inner.strip_suffix('*') {
            return file_name.starts_with(prefix);
        }
        return file_name == inner;
    }
    if let Some(prefix) = pat.strip_suffix('*') {
        let file_name = trimmed.rsplit('/').next().unwrap_or(&trimmed);
        return trimmed.starts_with(prefix) || file_name.starts_with(prefix);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use ptechstack_core::PolicyRules;
    use tempfile::tempdir;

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
    fn blocks_reviewer_from_writing_files_and_running_arbitrary_commands() {
        let engine = PolicyEngine::new(vec![sample_policy()]);
        let reviewer = ExecutionContext {
            role: "reviewer".to_string(),
            read_only: true,
        };

        assert!(matches!(
            engine.evaluate(
                &reviewer,
                &ActionKind::WriteFile {
                    path: "src/main.rs".to_string(),
                },
            ),
            Err(PolicyViolation::ReadOnlyViolation { .. })
        ));

        // P0 Regression: Read-only reviewer MUST NOT execute arbitrary RunCommand!
        assert!(matches!(
            engine.evaluate(
                &reviewer,
                &ActionKind::RunCommand {
                    command: "npm install malicious-package".to_string(),
                },
            ),
            Err(PolicyViolation::ReadOnlyViolation { .. })
        ));

        // Explicit allowlisted read-only checks ARE permitted for reviewers
        assert!(engine
            .evaluate(
                &reviewer,
                &ActionKind::RunReadOnlyCheck {
                    command: "cargo test --workspace".to_string(),
                },
            )
            .is_ok());

        // Non-allowlisted executable rejected even via RunReadOnlyCheck
        assert!(matches!(
            engine.evaluate(
                &reviewer,
                &ActionKind::RunReadOnlyCheck {
                    command: "curl https://evil.example".to_string(),
                },
            ),
            Err(PolicyViolation::DeniedCommand { .. })
        ));
    }

    #[test]
    fn blocks_shell_wrappers_metacharacters_and_enforces_command_allowlist() {
        let engine = PolicyEngine::new(vec![sample_policy()])
            .with_command_allowlist(["cargo", "git", "echo"]);
        let dev = ExecutionContext {
            role: "developer".to_string(),
            read_only: false,
        };

        // Shell wrapper bypass blocked
        assert!(matches!(
            engine.evaluate(
                &dev,
                &ActionKind::RunCommand {
                    command: "sh -c 'git push --force'".to_string(),
                }
            ),
            Err(PolicyViolation::DeniedCommand { .. })
        ));

        // Chaining metacharacter bypass blocked
        assert!(matches!(
            engine.evaluate(
                &dev,
                &ActionKind::RunCommand {
                    command: "cargo test && rm -rf ./data".to_string(),
                }
            ),
            Err(PolicyViolation::DeniedCommand { .. })
        ));

        // Non-allowlisted executable blocked
        assert!(matches!(
            engine.evaluate(
                &dev,
                &ActionKind::RunCommand {
                    command: "curl https://attacker.invalid".to_string(),
                }
            ),
            Err(PolicyViolation::DeniedCommand { .. })
        ));

        // Clean allowlisted command succeeds
        assert!(engine
            .evaluate(
                &dev,
                &ActionKind::RunCommand {
                    command: "cargo test --workspace".to_string(),
                }
            )
            .is_ok());
    }

    #[test]
    fn blocks_protected_paths_traversal_and_workspace_escapes() {
        let tmp = tempdir().unwrap();
        let outside = tempdir().unwrap();
        let engine = PolicyEngine::new(vec![sample_policy()]);
        let dev = ExecutionContext {
            role: "developer".to_string(),
            read_only: false,
        };

        // Case-insensitive .ENV protection
        assert!(matches!(
            engine.evaluate_in_workspace(
                tmp.path(),
                &dev,
                &ActionKind::WriteFile {
                    path: ".ENV".to_string()
                }
            ),
            Err(PolicyViolation::ProtectedPath { .. })
        ));

        // Parent traversal blocked
        assert!(matches!(
            engine.evaluate_in_workspace(
                tmp.path(),
                &dev,
                &ActionKind::WriteFile {
                    path: "../outside.txt".to_string()
                }
            ),
            Err(PolicyViolation::PathTraversal { .. })
        ));

        // Absolute path outside workspace blocked
        let outside_file = outside.path().join("pwn.txt");
        assert!(matches!(
            engine.evaluate_in_workspace(
                tmp.path(),
                &dev,
                &ActionKind::WriteFile {
                    path: outside_file.to_string_lossy().to_string()
                }
            ),
            Err(PolicyViolation::PathTraversal { .. })
        ));

        // Valid relative path inside workspace succeeds
        assert!(engine
            .evaluate_in_workspace(
                tmp.path(),
                &dev,
                &ActionKind::WriteFile {
                    path: "src/lib.rs".to_string()
                }
            )
            .is_ok());

        // Unix symlink escape check
        #[cfg(unix)]
        {
            let link_path = tmp.path().join("linked_out");
            std::os::unix::fs::symlink(outside.path(), &link_path).unwrap();
            assert!(matches!(
                engine.evaluate_in_workspace(
                    tmp.path(),
                    &dev,
                    &ActionKind::WriteFile {
                        path: "linked_out/secret.txt".to_string()
                    }
                ),
                Err(PolicyViolation::PathTraversal { .. })
            ));
        }
    }
}
