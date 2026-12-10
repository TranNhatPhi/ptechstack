use ptechstack_core::{AdapterTarget, ProjectConfig, UniversalSkill};
use ptechstack_registry::Registry;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;
use walkdir::WalkDir;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdapterCategory {
    LocalAgent,
    RemoteAssistant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncOptions {
    /// When true (default), root rule files (CLAUDE.md, GEMINI.md, AGENTS.md) are compiled
    /// as ultra-lean Progressive Disclosure indexes to minimize always-on per-turn token burn.
    pub compact: bool,
}

impl Default for SyncOptions {
    fn default() -> Self {
        Self { compact: true }
    }
}

#[derive(Debug, Error)]
pub enum AdapterError {
    #[error("I/O error writing {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Serialization error: {0}")]
    Serialization(String),
}

#[derive(Debug, Default, Clone)]
pub struct SyncReport {
    pub target: String,
    pub category: String,
    pub files_written: Vec<PathBuf>,
}

pub trait PtechstackAdapter {
    fn target(&self) -> AdapterTarget;
    fn category(&self) -> AdapterCategory;

    fn sync(
        &self,
        project_root: &Path,
        config: &ProjectConfig,
        registry: &Registry,
    ) -> Result<SyncReport, AdapterError> {
        self.sync_with_options(project_root, config, registry, &SyncOptions::default())
    }

    fn sync_with_options(
        &self,
        project_root: &Path,
        config: &ProjectConfig,
        registry: &Registry,
        options: &SyncOptions,
    ) -> Result<SyncReport, AdapterError>;
}

pub(crate) fn write_text(path: &Path, content: &str) -> Result<(), AdapterError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| AdapterError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::write(path, content).map_err(|source| AdapterError::Io {
        path: path.to_path_buf(),
        source,
    })
}

pub(crate) fn copy_skill_directory(
    skill: &UniversalSkill,
    dest_dir: &Path,
) -> Result<Vec<PathBuf>, AdapterError> {
    let mut written = Vec::new();
    for entry in WalkDir::new(&skill.source_dir)
        .into_iter()
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let rel = entry
            .path()
            .strip_prefix(&skill.source_dir)
            .unwrap_or(entry.path());
        let target_path = dest_dir.join(rel);
        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent).map_err(|source| AdapterError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        fs::copy(entry.path(), &target_path).map_err(|source| AdapterError::Io {
            path: target_path.clone(),
            source,
        })?;
        written.push(target_path);
    }
    Ok(written)
}

pub(crate) fn render_rules_for_mode(
    header_title: &str,
    skills_rel_dir: &str,
    config: &ProjectConfig,
    registry: &Registry,
    options: &SyncOptions,
) -> String {
    if options.compact {
        render_compact_rules_markdown(header_title, skills_rel_dir, config, registry)
    } else {
        render_project_rules_markdown(header_title, config, registry)
    }
}

/// Progressive Disclosure compact index: keeps always-on root rules ultra-lean (~150-350 tokens)
/// while pointing agents to lazy-load exact SKILL.md files only when needed.
pub(crate) fn render_compact_rules_markdown(
    header_title: &str,
    skills_rel_dir: &str,
    config: &ProjectConfig,
    registry: &Registry,
) -> String {
    let mut out = String::new();
    out.push_str(&format!("# {header_title}\n\n"));
    out.push_str(
        "> Managed by **Ptechstack** (Progressive Disclosure mode). Do NOT preload all skills — read only the `SKILL.md` for your current step.\n\n",
    );
    out.push_str(&format!("**Project**: `{}`\n\n", config.project_name));

    out.push_str("## Rules\n");
    for rule in &config.project_rules {
        out.push_str(&format!("- {rule}\n"));
    }

    out.push_str("\n## Skills Index (Lazy Load)\n");
    out.push_str("| Skill | Mode | Path |\n| --- | --- | --- |\n");
    for skill in registry.skills.values() {
        let mode = if skill.is_read_only() { "RO" } else { "RW" };
        out.push_str(&format!(
            "| `{}` | {mode} | `{skills_rel_dir}/{}/SKILL.md` |\n",
            skill.name(),
            skill.name()
        ));
    }

    out.push_str("\n## Workflows\n");
    for wf in registry.workflows.values() {
        let steps: Vec<&str> = wf.steps.iter().map(|s| s.skill.as_str()).collect();
        out.push_str(&format!("- `{}`: {}\n", wf.id, steps.join(" -> ")));
    }

    out.push_str("\n## Guardrails\n");
    out.push_str("- Never mark a task COMPLETED without verification evidence (`.ptechstack/evidence/`).\n");
    out.push_str("- Keep `RO` (reviewer/architect) roles strictly read-only.\n");

    out
}

pub(crate) fn render_project_rules_markdown(
    header_title: &str,
    config: &ProjectConfig,
    registry: &Registry,
) -> String {
    let mut out = String::new();
    out.push_str(&format!("# {header_title}\n\n"));
    out.push_str(&format!(
        "> Auto-generated by **Ptechstack** from one source of truth (`{}`). Do not edit generated files directly.\n\n",
        config.registry_dir.display()
    ));
    out.push_str(&format!("## Project: {}\n\n", config.project_name));
    if !config.description.is_empty() {
        out.push_str(&format!("{}\n\n", config.description));
    }

    out.push_str("## Engineering Rules\n\n");
    for rule in &config.project_rules {
        out.push_str(&format!("- {rule}\n"));
    }

    out.push_str("\n## Available Skills\n\n");
    for skill in registry.skills.values() {
        let mode = if skill.is_read_only() {
            "read-only"
        } else {
            "read-write"
        };
        out.push_str(&format!(
            "- `{}` ({mode}): {}\n",
            skill.name(),
            skill.frontmatter.description.trim()
        ));
    }

    out.push_str("\n## Standard Workflows\n\n");
    for wf in registry.workflows.values() {
        let steps: Vec<&str> = wf.steps.iter().map(|s| s.skill.as_str()).collect();
        out.push_str(&format!("- `{}`: {}\n", wf.id, steps.join(" -> ")));
    }

    out.push_str("\n## Enforced Safety Policies\n\n");
    for policy in registry.policies.values() {
        out.push_str(&format!(
            "- `{}` (v{}): auto_deploy_production={}, auto_merge_pr={}, reviewer_read_only={}\n",
            policy.id,
            policy.version,
            policy.rules.allow_auto_deploy_production,
            policy.rules.allow_auto_merge_pr,
            policy.rules.require_read_only_for_reviewers
        ));
    }

    out
}
