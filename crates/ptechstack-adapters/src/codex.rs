use crate::traits::{
    copy_skill_directory, render_rules_for_mode, write_text, AdapterCategory, AdapterError,
    PtechstackAdapter, SyncOptions, SyncReport,
};
use ptechstack_core::{AdapterTarget, ProjectConfig};
use ptechstack_registry::Registry;
use std::path::Path;

pub struct CodexAdapter;

impl PtechstackAdapter for CodexAdapter {
    fn target(&self) -> AdapterTarget {
        AdapterTarget::Codex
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

        // 1. AGENTS.md
        let rules_path = project_root.join("AGENTS.md");
        let rules_md = render_rules_for_mode(
            "AGENTS.md — Ptechstack",
            ".agents/skills",
            config,
            registry,
            options,
        );
        write_text(&rules_path, &rules_md)?;
        report.files_written.push(rules_path);

        // 2. .agents/skills/<skill>/
        let skills_root = project_root.join(".agents").join("skills");
        for skill in registry.skills.values() {
            let dest = skills_root.join(skill.name());
            let copied = copy_skill_directory(skill, &dest)?;
            report.files_written.extend(copied);
        }

        // 3. .codex/config.toml
        let config_path = project_root.join(".codex").join("config.toml");
        let toml_content = format!(
            "# Managed by Ptechstack\nproject_name = \"{}\"\nskills_path = \".agents/skills\"\napproval_policy = \"on-request\"\n",
            config.project_name.replace('"', "")
        );
        write_text(&config_path, &toml_content)?;
        report.files_written.push(config_path);

        Ok(report)
    }
}
