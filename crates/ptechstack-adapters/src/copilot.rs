use crate::traits::{
    render_rules_for_mode, write_text, AdapterCategory, AdapterError, PtechstackAdapter,
    SyncOptions, SyncReport,
};
use ptechstack_core::{AdapterTarget, ProjectConfig};
use ptechstack_registry::Registry;
use std::path::Path;

pub struct CopilotAdapter;

impl PtechstackAdapter for CopilotAdapter {
    fn target(&self) -> AdapterTarget {
        AdapterTarget::Copilot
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

        // 1. Always-on lean index (.github/copilot-instructions.md)
        let root_path = project_root.join(".github").join("copilot-instructions.md");
        let root_md = render_rules_for_mode(
            "GitHub Copilot Instructions — Ptechstack",
            ".github/instructions",
            config,
            registry,
            options,
        );
        write_text(&root_path, &root_md)?;
        report.files_written.push(root_path);

        // 2. Lazy-loaded instruction modules (.github/instructions/<skill>.instructions.md)
        let inst_dir = project_root.join(".github").join("instructions");
        for skill in registry.skills.values() {
            let desc = skill
                .frontmatter
                .description
                .trim()
                .replace('\\', "/")
                .replace('"', "'");
            let mode = if skill.is_read_only() {
                "read-only"
            } else {
                "read-write"
            };
            let content = format!(
                "---\ndescription: \"{desc}\"\napplyTo: \"**/*\"\n---\n\n> **Ptechstack Skill**: `{}` | **Mode**: {mode}\n\n{}\n",
                skill.name(),
                skill.body.trim()
            );
            let out_path = inst_dir.join(format!("{}.instructions.md", skill.name()));
            write_text(&out_path, &content)?;
            report.files_written.push(out_path);
        }

        Ok(report)
    }
}
