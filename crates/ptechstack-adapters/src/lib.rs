pub mod chatgpt;
pub mod claude_code;
pub mod codex;
pub mod copilot;
pub mod cursor;
pub mod custom;
pub mod gemini_cli;
pub mod traits;
pub mod windsurf;

pub use chatgpt::ChatGptAdapter;
pub use claude_code::ClaudeCodeAdapter;
pub use codex::CodexAdapter;
pub use copilot::CopilotAdapter;
pub use cursor::CursorAdapter;
pub use custom::{discover_custom_adapters, CustomAdapterManifest};
pub use gemini_cli::GeminiCliAdapter;
pub use traits::{AdapterCategory, AdapterError, PtechstackAdapter, SyncOptions, SyncReport};
pub use windsurf::WindsurfAdapter;

use ptechstack_core::AdapterTarget;

pub fn adapter_for(target: AdapterTarget) -> Box<dyn PtechstackAdapter> {
    match target {
        AdapterTarget::ClaudeCode => Box::new(ClaudeCodeAdapter),
        AdapterTarget::GeminiCli => Box::new(GeminiCliAdapter),
        AdapterTarget::Codex => Box::new(CodexAdapter),
        AdapterTarget::ChatgptWeb => Box::new(ChatGptAdapter),
        AdapterTarget::Cursor => Box::new(CursorAdapter),
        AdapterTarget::Copilot => Box::new(CopilotAdapter),
        AdapterTarget::Windsurf => Box::new(WindsurfAdapter),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ptechstack_core::{ProjectConfig, SkillCategory, SkillFrontmatter, UniversalSkill};
    use ptechstack_registry::Registry;
    use std::fs;
    use std::path::PathBuf;
    use tempfile::tempdir;

    fn sample_registry(skill_dir: PathBuf) -> Registry {
        let mut reg = Registry::default();
        reg.skills.insert(
            "code-review".to_string(),
            UniversalSkill {
                frontmatter: SkillFrontmatter {
                    name: "code-review".to_string(),
                    version: "1.0.0".to_string(),
                    description: "Structured read-only security and quality review".to_string(),
                    category: Some(SkillCategory::Review),
                    read_only: true,
                    allowed_tools: vec![],
                    tags: vec!["review".to_string()],
                },
                body: "# Review\nInspect code carefully without modifying files.".to_string(),
                source_dir: skill_dir,
                references: vec![],
                scripts: vec![],
                schemas: vec![],
                examples: vec![],
            },
        );
        reg
    }

    #[test]
    fn syncs_cursor_copilot_and_windsurf_in_progressive_disclosure_mode() {
        let tmp = tempdir().unwrap();
        let skill_dir = tmp.path().join("src-skill");
        fs::create_dir_all(&skill_dir).unwrap();
        fs::write(skill_dir.join("SKILL.md"), "---\nname: code-review\n---\nBody\n").unwrap();

        let cfg = ProjectConfig::default();
        let reg = sample_registry(skill_dir);
        let opts = SyncOptions { compact: true };

        // Cursor (.cursor/rules/ptechstack-core.mdc + alwaysApply: false per skill)
        let cursor_rep = adapter_for(AdapterTarget::Cursor)
            .sync_with_options(tmp.path(), &cfg, &reg, &opts)
            .unwrap();
        assert_eq!(cursor_rep.files_written.len(), 2);
        let skill_mdc =
            fs::read_to_string(tmp.path().join(".cursor/rules/code-review.mdc")).unwrap();
        assert!(skill_mdc.contains("alwaysApply: false"));

        // GitHub Copilot (.github/copilot-instructions.md + .github/instructions/*.instructions.md)
        let copilot_rep = adapter_for(AdapterTarget::Copilot)
            .sync_with_options(tmp.path(), &cfg, &reg, &opts)
            .unwrap();
        assert_eq!(copilot_rep.files_written.len(), 2);
        assert!(tmp.path().join(".github/copilot-instructions.md").is_file());
        assert!(tmp
            .path()
            .join(".github/instructions/code-review.instructions.md")
            .is_file());

        // Windsurf (.windsurf/rules/ptechstack-core.md + trigger: model_decision per skill)
        let windsurf_rep = adapter_for(AdapterTarget::Windsurf)
            .sync_with_options(tmp.path(), &cfg, &reg, &opts)
            .unwrap();
        assert_eq!(windsurf_rep.files_written.len(), 2);
        let ws_skill =
            fs::read_to_string(tmp.path().join(".windsurf/rules/code-review.md")).unwrap();
        assert!(ws_skill.contains("trigger: model_decision"));
    }
}
