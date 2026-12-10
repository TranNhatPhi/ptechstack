use crate::traits::{
    copy_skill_directory, render_rules_for_mode, write_text, AdapterCategory, AdapterError,
    PtechstackAdapter, SyncOptions, SyncReport,
};
use ptechstack_core::{AdapterTarget, ProjectConfig};
use ptechstack_registry::Registry;
use serde_json::json;
use std::path::Path;

pub struct GeminiCliAdapter;

impl PtechstackAdapter for GeminiCliAdapter {
    fn target(&self) -> AdapterTarget {
        AdapterTarget::GeminiCli
    }

    fn category(&self) -> AdapterCategory {
        AdapterCategory::LocalAgent
    }

    fn sync_with_options(
        &self,
        project_root: &Path,
        config: &ProjectConfig,
        registry: &Registry,
        options: &SyncOptions,
    ) -> Result<SyncReport, AdapterError> {
        let mut report = SyncReport {
            target: self.target().as_str().to_string(),
            category: "local_agent".to_string(),
            files_written: Vec::new(),
        };

        // 1. GEMINI.md
        let rules_path = project_root.join("GEMINI.md");
        let rules_md = render_rules_for_mode(
            "GEMINI.md — Ptechstack",
            ".gemini/skills",
            config,
            registry,
            options,
        );
        write_text(&rules_path, &rules_md)?;
        report.files_written.push(rules_path);

        // 2. .gemini/skills/<skill>/
        let skills_root = project_root.join(".gemini").join("skills");
        for skill in registry.skills.values() {
            let dest = skills_root.join(skill.name());
            let copied = copy_skill_directory(skill, &dest)?;
            report.files_written.extend(copied);
        }

        // 3. .gemini/agents/reviewer.md
        let reviewer_path = project_root.join(".gemini").join("agents").join("reviewer.md");
        write_text(
            &reviewer_path,
            "# Reviewer Subagent\n\nMode: read-only\nSkill: `code-review`\n\nAudit diffs for correctness, security, and test coverage without editing files.\n",
        )?;
        report.files_written.push(reviewer_path);

        // 4. .gemini/settings.json
        let settings_path = project_root.join(".gemini").join("settings.json");
        let settings = json!({
            "managedBy": "ptechstack",
            "contextFileName": "GEMINI.md",
            "skillsDir": ".gemini/skills"
        });
        let settings_json = serde_json::to_string_pretty(&settings)
            .map_err(|e| AdapterError::Serialization(e.to_string()))?;
        write_text(&settings_path, &settings_json)?;
        report.files_written.push(settings_path);

        Ok(report)
    }
}
