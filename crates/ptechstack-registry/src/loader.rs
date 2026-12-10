use ptechstack_core::{PackManifest, PolicyDefinition, SkillFrontmatter, UniversalSkill, WorkflowDefinition};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;
use walkdir::WalkDir;

#[derive(Debug, Error)]
pub enum RegistryError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("YAML parse error in {path}: {source}")]
    Yaml {
        path: PathBuf,
        #[source]
        source: serde_yaml::Error,
    },

    #[error("Invalid SKILL.md frontmatter in {path}: {reason}")]
    InvalidFrontmatter { path: PathBuf, reason: String },
}

#[derive(Debug, Default, Clone)]
pub struct Registry {
    pub pack: Option<PackManifest>,
    pub skills: BTreeMap<String, UniversalSkill>,
    pub workflows: BTreeMap<String, WorkflowDefinition>,
    pub policies: BTreeMap<String, PolicyDefinition>,
}

impl Registry {
    pub fn load_from_dir(root: &Path) -> Result<Self, RegistryError> {
        let mut reg = Self::default();

        let pack_file = root.join("ptechstack-pack.yaml");
        if pack_file.is_file() {
            let content = fs::read_to_string(&pack_file).map_err(|source| RegistryError::Io {
                path: pack_file.clone(),
                source,
            })?;
            let manifest: PackManifest =
                serde_yaml::from_str(&content).map_err(|source| RegistryError::Yaml {
                    path: pack_file,
                    source,
                })?;
            reg.pack = Some(manifest);
        }

        let skills_dir = root.join("skills");
        if skills_dir.is_dir() {
            for entry in fs::read_dir(&skills_dir).map_err(|source| RegistryError::Io {
                path: skills_dir.clone(),
                source,
            })? {
                let entry = entry.map_err(|source| RegistryError::Io {
                    path: skills_dir.clone(),
                    source,
                })?;
                let dir = entry.path();
                if !dir.is_dir() {
                    continue;
                }
                let skill_file = dir.join("SKILL.md");
                if !skill_file.is_file() {
                    continue;
                }
                let raw = fs::read_to_string(&skill_file).map_err(|source| RegistryError::Io {
                    path: skill_file.clone(),
                    source,
                })?;
                let (frontmatter, body) = parse_skill_markdown(&raw, &skill_file)?;
                let skill = UniversalSkill {
                    references: collect_files(&dir.join("references")),
                    scripts: collect_files(&dir.join("scripts")),
                    schemas: collect_files(&dir.join("schemas")),
                    examples: collect_files(&dir.join("examples")),
                    source_dir: dir,
                    body,
                    frontmatter,
                };
                reg.skills.insert(skill.name().to_string(), skill);
            }
        }

        let workflows_dir = root.join("workflows");
        if workflows_dir.is_dir() {
            for path in collect_yaml_files(&workflows_dir) {
                let raw = fs::read_to_string(&path).map_err(|source| RegistryError::Io {
                    path: path.clone(),
                    source,
                })?;
                let wf: WorkflowDefinition =
                    serde_yaml::from_str(&raw).map_err(|source| RegistryError::Yaml {
                        path,
                        source,
                    })?;
                reg.workflows.insert(wf.id.clone(), wf);
            }
        }

        let policies_dir = root.join("policies");
        if policies_dir.is_dir() {
            for path in collect_yaml_files(&policies_dir) {
                let raw = fs::read_to_string(&path).map_err(|source| RegistryError::Io {
                    path: path.clone(),
                    source,
                })?;
                let policy: PolicyDefinition =
                    serde_yaml::from_str(&raw).map_err(|source| RegistryError::Yaml {
                        path,
                        source,
                    })?;
                reg.policies.insert(policy.id.clone(), policy);
            }
        }

        Ok(reg)
    }

    /// Merges another registry (e.g., a community GitHub pack or team override) into this registry.
    /// Entries in `other` override matching keys in `self`.
    pub fn merge(&mut self, other: Registry) {
        for (k, v) in other.skills {
            self.skills.insert(k, v);
        }
        for (k, v) in other.workflows {
            self.workflows.insert(k, v);
        }
        for (k, v) in other.policies {
            self.policies.insert(k, v);
        }
    }
}

pub fn parse_skill_markdown(
    raw: &str,
    path: &Path,
) -> Result<(SkillFrontmatter, String), RegistryError> {
    let normalized = raw.replace("\r\n", "\n");
    let rest = normalized
        .strip_prefix("---\n")
        .ok_or_else(|| RegistryError::InvalidFrontmatter {
            path: path.to_path_buf(),
            reason: "SKILL.md must begin with YAML frontmatter delimited by '---'".to_string(),
        })?;

    let end_idx = rest
        .find("\n---\n")
        .or_else(|| rest.find("\n---"))
        .ok_or_else(|| RegistryError::InvalidFrontmatter {
            path: path.to_path_buf(),
            reason: "Missing closing '---' delimiter for YAML frontmatter".to_string(),
        })?;

    let yaml_part = &rest[..end_idx];
    let body_part = rest[end_idx + 4..].trim_start_matches('\n').to_string();

    let frontmatter: SkillFrontmatter =
        serde_yaml::from_str(yaml_part).map_err(|source| RegistryError::Yaml {
            path: path.to_path_buf(),
            source,
        })?;

    Ok((frontmatter, body_part))
}

fn collect_files(dir: &Path) -> Vec<PathBuf> {
    if !dir.is_dir() {
        return Vec::new();
    }
    let mut files: Vec<PathBuf> = WalkDir::new(dir)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .map(|e| e.into_path())
        .collect();
    files.sort();
    files
}

fn collect_yaml_files(dir: &Path) -> Vec<PathBuf> {
    collect_files(dir)
        .into_iter()
        .filter(|p| {
            matches!(
                p.extension().and_then(|e| e.to_str()),
                Some("yaml") | Some("yml")
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_skill_markdown() {
        let md = "---\nname: code-review\nversion: 1.0.0\ndescription: Evidence-based review skill.\nread_only: true\n---\n\n# Objective\nReview code.\n";
        let (fm, body) = parse_skill_markdown(md, Path::new("SKILL.md")).unwrap();
        assert_eq!(fm.name, "code-review");
        assert!(fm.read_only);
        assert!(body.contains("# Objective"));
    }
}
