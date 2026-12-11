use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AdapterTarget {
    ClaudeCode,
    GeminiCli,
    Codex,
    ChatgptWeb,
    Cursor,
    Copilot,
    Windsurf,
}

impl AdapterTarget {
    pub fn all() -> Vec<Self> {
        vec![
            Self::ClaudeCode,
            Self::GeminiCli,
            Self::Codex,
            Self::ChatgptWeb,
            Self::Cursor,
            Self::Copilot,
            Self::Windsurf,
        ]
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude-code",
            Self::GeminiCli => "gemini-cli",
            Self::Codex => "codex",
            Self::ChatgptWeb => "chatgpt-web",
            Self::Cursor => "cursor",
            Self::Copilot => "copilot",
            Self::Windsurf => "windsurf",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegistrySourceKind {
    Local,
    Github,
    GitUrl,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistrySource {
    pub name: String,
    pub kind: RegistrySourceKind,
    /// Local path (e.g. "./registry"), GitHub shorthand ("owner/repo" or "owner/repo@ref"), or git URL.
    pub location: String,
    #[serde(default)]
    pub subdir: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub project_name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_registry_dir")]
    pub registry_dir: PathBuf,
    #[serde(default = "AdapterTarget::all")]
    pub adapters: Vec<AdapterTarget>,
    #[serde(default)]
    pub installed_packs: Vec<RegistrySource>,
    #[serde(default)]
    pub project_rules: Vec<String>,
}

fn default_registry_dir() -> PathBuf {
    PathBuf::from(".ptechstack/registry")
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            project_name: "my-project".to_string(),
            description: "Managed by Ptechstack".to_string(),
            registry_dir: default_registry_dir(),
            adapters: AdapterTarget::all(),
            installed_packs: Vec::new(),
            project_rules: vec![
                "Follow Ptechstack workflows for non-trivial changes.".to_string(),
                "Never declare completion without running tests and recording evidence.".to_string(),
                "Keep code-review roles strictly read-only.".to_string(),
            ],
        }
    }
}
