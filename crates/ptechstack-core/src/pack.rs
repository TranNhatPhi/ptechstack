use serde::{Deserialize, Serialize};

/// Category of a shareable community or team Ptechstack library pack (ptechstack-pack.yaml).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum PackCategory {
    #[default]
    General,
    LanguageStack,
    ProviderExtension,
    Security,
    Domain,
    Organization,
}

/// Manifest stored at the root of any community or private GitHub Ptechstack library repo (`ptechstack-pack.yaml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default = "default_license")]
    pub license: String,
    #[serde(default)]
    pub repository: Option<String>,
    #[serde(default)]
    pub category: PackCategory,
    #[serde(default)]
    pub compatible_adapters: Vec<String>,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub workflows: Vec<String>,
    #[serde(default)]
    pub policies: Vec<String>,
}

fn default_license() -> String {
    "MIT".to_string()
}
