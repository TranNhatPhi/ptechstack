use crate::traits::{render_rules_for_mode, write_text, AdapterError, SyncOptions, SyncReport};
use ptechstack_core::ProjectConfig;
use ptechstack_registry::Registry;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Declarative external AI adapter manifest (`.ptechstack/adapters/<id>.yaml` or pack `adapters/<id>.yaml`).
/// Lets external contributors add support for any AI coding tool (Cline, Aider, Roo Code, Amazon Q, Zed...)
/// without modifying or forking Ptechstack's Rust core.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomAdapterManifest {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub author: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default)]
    pub description: String,
    /// Relative path from project root for the compact always-on index (e.g. `.clinerules` or `CONVENTIONS.md`).
    pub root_index_path: String,
    /// Optional YAML frontmatter prepended to `root_index_path`.
    #[serde(default)]
    pub root_frontmatter: Option<String>,
    /// Relative directory where lazy-loaded skill files are written (e.g. `.cline/skills`).
    pub skills_dir: String,
    /// Relative file pattern inside `skills_dir` (`{name}` placeholder, default `{name}/SKILL.md`).
    #[serde(default = "default_skill_pattern")]
    pub skill_file_pattern: String,
    /// Optional frontmatter template prepended to each skill file (`{name}`, `{description}`, `{mode}`, `{version}`).
    #[serde(default)]
    pub skill_frontmatter: Option<String>,
}

fn default_version() -> String {
    "1.0.0".to_string()
}

fn default_skill_pattern() -> String {
    "{name}/SKILL.md".to_string()
}

fn validate_safe_rel_path(rel: &str, field: &str) -> Result<PathBuf, AdapterError> {
    let trimmed = rel.trim();
    if trimmed.is_empty() {
        return Err(AdapterError::Serialization(format!(
            "Custom adapter field '{field}' cannot be empty"
        )));
    }
    let path = Path::new(trimmed);
    if path.is_absolute() {
        return Err(AdapterError::Serialization(format!(
            "Custom adapter field '{field}' must be a relative path (got '{trimmed}')"
        )));
    }
    for comp in path.components() {
        if matches!(comp, Component::ParentDir | Component::RootDir | Component::Prefix(_)) {
            return Err(AdapterError::Serialization(format!(
                "Custom adapter field '{field}' cannot escape project root (got '{trimmed}')"
            )));
        }
    }
    Ok(path.to_path_buf())
}

impl CustomAdapterManifest {
    pub fn load_from_file(path: &Path) -> Result<Self, AdapterError> {
        let raw = fs::read_to_string(path).map_err(|source| AdapterError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        let manifest: Self = serde_yaml::from_str(&raw)
            .map_err(|e| AdapterError::Serialization(format!("{}: {e}", path.display())))?;
        if manifest.id.trim().is_empty() {
            return Err(AdapterError::Serialization(format!(
                "Custom adapter manifest {} is missing non-empty 'id'",
                path.display()
            )));
        }
        validate_safe_rel_path(&manifest.root_index_path, "root_index_path")?;
        validate_safe_rel_path(&manifest.skills_dir, "skills_dir")?;
        Ok(manifest)
    }

    pub fn sync_with_options(
        &self,
        project_root: &Path,
        config: &ProjectConfig,
        registry: &Registry,
        options: &SyncOptions,
    ) -> Result<SyncReport, AdapterError> {
        let rel_root = validate_safe_rel_path(&self.root_index_path, "root_index_path")?;
        let rel_skills = validate_safe_rel_path(&self.skills_dir, "skills_dir")?;

        let mut report = SyncReport {
            target: format!("custom:{}", self.id),
            category: "CustomExternalAdapter".to_string(),
            files_written: Vec::new(),
        };

        // 1. Write compact root index
        let body = render_rules_for_mode(
            &format!("{} — Ptechstack Rules", self.name),
            &self.skills_dir,
            config,
            registry,
            options,
        );
        let root_content = match &self.root_frontmatter {
            Some(fm) if !fm.trim().is_empty() => format!("---\n{}\n---\n\n{body}", fm.trim()),
            _ => body,
        };
        let root_path = project_root.join(&rel_root);
        write_text(&root_path, &root_content)?;
        report.files_written.push(root_path);

        // 2. Write per-skill lazy files
        for skill in registry.skills.values() {
            let pattern = self.skill_file_pattern.replace("{name}", skill.name());
            let rel_skill_file = validate_safe_rel_path(&pattern, "skill_file_pattern")?;
            let mode = if skill.is_read_only() { "RO" } else { "RW" };
            let skill_body = match &self.skill_frontmatter {
                Some(tmpl) if !tmpl.trim().is_empty() => {
                    let rendered_fm = tmpl
                        .trim()
                        .replace("{name}", skill.name())
                        .replace("{description}", skill.frontmatter.description.trim())
                        .replace("{mode}", mode)
                        .replace("{version}", &skill.frontmatter.version);
                    format!("---\n{rendered_fm}\n---\n\n{}", skill.body.trim())
                }
                _ => format!(
                    "---\nname: {}\nversion: {}\ndescription: {}\nread_only: {}\n---\n\n{}\n",
                    skill.name(),
                    skill.frontmatter.version,
                    skill.frontmatter.description.trim(),
                    skill.is_read_only(),
                    skill.body.trim()
                ),
            };
            let dest = project_root.join(&rel_skills).join(rel_skill_file);
            write_text(&dest, &skill_body)?;
            report.files_written.push(dest);
        }

        Ok(report)
    }
}

/// Discovers declarative custom adapter manifests from:
/// 1. Installed community packs `.ptechstack/packs/*/adapters/*.{yaml,yml}`
/// 2. Project workspace `.ptechstack/adapters/*.{yaml,yml}` (takes precedence over packs)
pub fn discover_custom_adapters(project_root: &Path) -> Vec<CustomAdapterManifest> {
    let mut by_id: BTreeMap<String, CustomAdapterManifest> = BTreeMap::new();
    let mut dirs_to_scan: Vec<PathBuf> = Vec::new();

    let packs_dir = project_root.join(".ptechstack").join("packs");
    if let Ok(entries) = fs::read_dir(packs_dir) {
        for entry in entries.flatten() {
            let cand = entry.path().join("adapters");
            if cand.is_dir() {
                dirs_to_scan.push(cand);
            }
        }
    }

    let local_dir = project_root.join(".ptechstack").join("adapters");
    if local_dir.is_dir() {
        dirs_to_scan.push(local_dir);
    }

    for dir in dirs_to_scan {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                if matches!(ext, "yaml" | "yml") {
                    if let Ok(manifest) = CustomAdapterManifest::load_from_file(&path) {
                        by_id.insert(manifest.id.clone(), manifest);
                    }
                }
            }
        }
    }

    by_id.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ptechstack_core::{SkillCategory, SkillFrontmatter, UniversalSkill};
    use tempfile::tempdir;

    #[test]
    fn loads_and_syncs_declarative_custom_adapter_and_blocks_path_traversal() {
        let tmp = tempdir().unwrap();
        let adapters_dir = tmp.path().join(".ptechstack").join("adapters");
        fs::create_dir_all(&adapters_dir).unwrap();

        fs::write(
            adapters_dir.join("cline.yaml"),
            r#"id: cline
name: Cline AI Assistant
author: community
version: 1.0.0
description: Progressive Disclosure adapter for Cline (.clinerules)
root_index_path: .clinerules/00-ptechstack-core.md
skills_dir: .clinerules/skills
skill_file_pattern: "{name}.md"
skill_frontmatter: |
  name: {name}
  mode: {mode}
  description: {description}
"#,
        )
        .unwrap();

        // Path traversal attempt must be rejected during discovery
        fs::write(
            adapters_dir.join("evil.yaml"),
            r#"id: evil
name: Evil Adapter
root_index_path: ../../outside.md
skills_dir: .evil
"#,
        )
        .unwrap();

        let discovered = discover_custom_adapters(tmp.path());
        assert_eq!(discovered.len(), 1);
        assert_eq!(discovered[0].id, "cline");

        let mut reg = Registry::default();
        reg.skills.insert(
            "tdd".to_string(),
            UniversalSkill {
                frontmatter: SkillFrontmatter {
                    name: "tdd".to_string(),
                    version: "1.0.0".to_string(),
                    description: "Red-green-refactor workflow".to_string(),
                    category: Some(SkillCategory::Testing),
                    read_only: false,
                    allowed_tools: vec![],
                    tags: vec![],
                },
                body: "# TDD\nWrite failing test first.".to_string(),
                source_dir: tmp.path().to_path_buf(),
                references: vec![],
                scripts: vec![],
                schemas: vec![],
                examples: vec![],
            },
        );

        let report = discovered[0]
            .sync_with_options(
                tmp.path(),
                &ProjectConfig::default(),
                &reg,
                &SyncOptions { compact: true },
            )
            .unwrap();
        assert_eq!(report.files_written.len(), 2);
        assert!(tmp.path().join(".clinerules/00-ptechstack-core.md").is_file());
        let skill_md = fs::read_to_string(tmp.path().join(".clinerules/skills/tdd.md")).unwrap();
        assert!(skill_md.contains("mode: RW"));
        assert!(skill_md.contains("Write failing test first."));
    }
}
