use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkillCategory {
    Discovery,
    Architecture,
    Implementation,
    Testing,
    Review,
    Verification,
    Operations,
}

fn default_version() -> String {
    "0.1.0".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillFrontmatter {
    pub name: String,
    #[serde(default = "default_version")]
    pub version: String,
    pub description: String,
    #[serde(default)]
    pub category: Option<SkillCategory>,
    #[serde(default)]
    pub read_only: bool,
    #[serde(default)]
    pub allowed_tools: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UniversalSkill {
    pub frontmatter: SkillFrontmatter,
    pub body: String,
    pub source_dir: PathBuf,
    #[serde(default)]
    pub references: Vec<PathBuf>,
    #[serde(default)]
    pub scripts: Vec<PathBuf>,
    #[serde(default)]
    pub schemas: Vec<PathBuf>,
    #[serde(default)]
    pub examples: Vec<PathBuf>,
}

impl UniversalSkill {
    pub fn name(&self) -> &str {
        &self.frontmatter.name
    }

    pub fn is_read_only(&self) -> bool {
        self.frontmatter.read_only
    }
}
