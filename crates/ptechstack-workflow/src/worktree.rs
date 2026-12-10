use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeInfo {
    pub task_id: String,
    pub role: String,
    pub branch: String,
    pub path: PathBuf,
}

pub struct WorktreeManager;

impl WorktreeManager {
    pub fn sanitize_segment(raw: &str) -> String {
        raw.chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect()
    }

    pub fn branch_name(task_id: &str, role: &str) -> String {
        format!(
            "ptechstack/{}/{}",
            Self::sanitize_segment(task_id),
            Self::sanitize_segment(role)
        )
    }

    pub fn worktree_path(project_root: &Path, task_id: &str, role: &str) -> PathBuf {
        project_root.join(".ptechstack").join("worktrees").join(format!(
            "{}-{}",
            Self::sanitize_segment(task_id),
            Self::sanitize_segment(role)
        ))
    }

    /// Creates an isolated Git worktree and dedicated branch for an agent role.
    pub fn create(
        project_root: &Path,
        task_id: &str,
        role: &str,
        base_ref: Option<&str>,
    ) -> Result<WorktreeInfo, String> {
        let branch = Self::branch_name(task_id, role);
        let wt_path = Self::worktree_path(project_root, task_id, role);

        if let Some(parent) = wt_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("Failed creating worktrees dir: {e}"))?;
        }

        let mut cmd = Command::new("git");
        cmd.current_dir(project_root)
            .args(["worktree", "add", "-b", &branch])
            .arg(&wt_path);
        if let Some(base) = base_ref {
            cmd.arg(base);
        }

        let output = cmd
            .output()
            .map_err(|e| format!("Failed to invoke git worktree add: {e}"))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("git worktree add failed: {}", stderr.trim()));
        }

        Ok(WorktreeInfo {
            task_id: task_id.to_string(),
            role: role.to_string(),
            branch,
            path: wt_path,
        })
    }

    /// Removes an isolated Git worktree safely.
    pub fn remove(project_root: &Path, task_id: &str, role: &str, force: bool) -> Result<(), String> {
        let wt_path = Self::worktree_path(project_root, task_id, role);
        let mut cmd = Command::new("git");
        cmd.current_dir(project_root).args(["worktree", "remove"]);
        if force {
            cmd.arg("--force");
        }
        cmd.arg(&wt_path);

        let output = cmd
            .output()
            .map_err(|e| format!("Failed to invoke git worktree remove: {e}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("git worktree remove failed: {}", stderr.trim()));
        }
        Ok(())
    }

    /// Lists active Git worktrees via `git worktree list`.
    pub fn list(project_root: &Path) -> Result<String, String> {
        let output = Command::new("git")
            .current_dir(project_root)
            .args(["worktree", "list"])
            .output()
            .map_err(|e| format!("Failed to invoke git worktree list: {e}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("git worktree list failed: {}", stderr.trim()));
        }
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_clean_branch_and_worktree_names() {
        assert_eq!(
            WorktreeManager::branch_name("TASK-001", "Developer"),
            "ptechstack/task-001/developer"
        );
        let p = WorktreeManager::worktree_path(Path::new("/repo"), "TASK-001", "reviewer");
        assert!(p.ends_with("task-001-reviewer"));
    }
}
