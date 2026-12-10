use crate::traits::{
    copy_skill_directory, render_project_rules_markdown, write_text, AdapterCategory, AdapterError,
    PstackAdapter, SyncReport,
};
use pstack_core::{AdapterTarget, ProjectConfig};
use pstack_registry::Registry;
use std::path::Path;

pub struct CodexAdapter;

impl PstackAdapter for CodexAdapter {
    fn target(&self) -> AdapterTarget {
        AdapterTarget::Codex
    }

    fn category(&self) -> AdapterCategory {
        AdapterCategory::LocalAgent
    }

    fn sync(
        &self,
        project_root: &Path,
        config: &ProjectConfig,
        registry: &Registry,
    ) -> Result<SyncReport, AdapterError> {
        let mut report = SyncReport {
            target: self.target().as_str().to_string(),
            category: "local_agent".to_string(),
            files_written: Vec::new(),
        };

        // 1. AGENTS.md
        let rules_path = project_root.join("AGENTS.md");
        let rules_md = render_project_rules_markdown("AGENTS.md — Universal Pstack", config, registry);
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
            "# Managed by Universal Pstack\nproject_name = \"{}\"\nskills_path = \".agents/skills\"\napproval_policy = \"on-request\"\n",
            config.project_name.replace('"', "")
        );
        write_text(&config_path, &toml_content)?;
        report.files_written.push(config_path);

        Ok(report)
    }
}
