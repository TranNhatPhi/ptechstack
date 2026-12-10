use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Adaptive workflow ceremony tier to avoid over-ceremony token burn on small tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowTier {
    /// Minimal loop (tdd -> verify) for small bugfixes or minor edits.
    Quick,
    /// Full engineering loop (investigate -> plan -> approve -> tdd -> review -> verify).
    #[default]
    Standard,
    /// High-assurance loop adding explicit security audit & strict evidence requirements.
    Strict,
}

impl WorkflowTier {
    pub fn default_workflow_id(&self) -> &'static str {
        match self {
            Self::Quick => "tdd-implementation",
            Self::Standard | Self::Strict => "feature-development",
        }
    }
}

/// Deterministic, dependency-free token approximation (~4 chars/token for mixed English + code).
pub fn estimate_tokens(text: &str) -> usize {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return 0;
    }
    let char_est = trimmed.chars().count().div_ceil(4);
    let word_est = (trimmed.split_whitespace().count() * 4).div_ceil(3);
    char_est.max(word_est)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileTokenMetric {
    pub path: PathBuf,
    pub category: String,
    pub bytes: usize,
    pub estimated_tokens: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TokenBudgetReport {
    pub max_always_on_tokens: usize,
    pub always_on_files: Vec<FileTokenMetric>,
    pub lazy_skill_files: Vec<FileTokenMetric>,
    pub average_always_on_tokens: usize,
    pub total_lazy_skill_tokens: usize,
    pub monolithic_baseline_tokens: usize,
    pub estimated_savings_percent: f64,
    pub warnings: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimates_tokens_consistently() {
        assert_eq!(estimate_tokens(""), 0);
        assert_eq!(estimate_tokens("   "), 0);
        let sample = "Perform an evidence-based code review with file and line references.";
        let tokens = estimate_tokens(sample);
        assert!((12..=25).contains(&tokens));
    }
}
