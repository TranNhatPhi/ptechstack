use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyRules {
    #[serde(default = "default_true")]
    pub forbid_secrets_in_project_files: bool,
    #[serde(default = "default_true")]
    pub require_read_only_for_reviewers: bool,
    #[serde(default)]
    pub allow_auto_deploy_production: bool,
    #[serde(default)]
    pub allow_auto_merge_pr: bool,
}

fn default_true() -> bool {
    true
}

impl Default for PolicyRules {
    fn default() -> Self {
        Self {
            forbid_secrets_in_project_files: true,
            require_read_only_for_reviewers: true,
            allow_auto_deploy_production: false,
            allow_auto_merge_pr: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyDefinition {
    pub id: String,
    pub version: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub rules: PolicyRules,
    #[serde(default)]
    pub protected_paths: Vec<String>,
    #[serde(default)]
    pub denied_command_patterns: Vec<String>,
}
