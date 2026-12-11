use crate::traits::{
    render_rules_for_mode, write_text, AdapterCategory, AdapterError, PtechstackAdapter,
    SyncOptions, SyncReport,
};
use ptechstack_core::{AdapterTarget, ProjectConfig};
use ptechstack_registry::Registry;
use std::path::Path;

pub struct WindsurfAdapter;

impl PtechstackAdapter for WindsurfAdapter {
    fn target(&self) -> AdapterTarget {
        AdapterTarget::Windsurf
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

        let rules_dir = project_root.join(".windsurf").join("rules");

        // 1. Always-on core index (.windsurf/rules/ptechstack-core.md)
        let core_body = render_rules_for_mode(
            "Windsurf Rules — Ptechstack",
            ".windsurf/rules",
            config,
            registry,
            options,
        );
        let core_md = format!(
            "---\ntrigger: always_on\ndescription: \"Ptechstack core repo invariants and lazy skill index\"\n---\n\n{}",
            core_body
        );
        let core_path = rules_dir.join("ptechstack-core.md");
        write_text(&core_path, &core_md)?;
        report.files_written.push(core_path);

        // 2. Model-decision lazy-loaded skills (.windsurf/rules/<skill>.md)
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
                "---\ntrigger: model_decision\ndescription: \"{desc}\"\n---\n\n> **Ptechstack Skill**: `{}` | **Mode**: {mode}\n\n{}\n",
                skill.name(),
                skill.body.trim()
            );
            let out_path = rules_dir.join(format!("{}.md", skill.name()));
            write_text(&out_path, &content)?;
            report.files_written.push(out_path);
        }

        Ok(report)
    }
}
