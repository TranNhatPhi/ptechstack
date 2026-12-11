use crate::traits::{
    render_rules_for_mode, write_text, AdapterCategory, AdapterError, PtechstackAdapter,
    SyncOptions, SyncReport,
};
use ptechstack_core::{AdapterTarget, ProjectConfig};
use ptechstack_registry::Registry;
use std::path::Path;

pub struct CursorAdapter;

impl PtechstackAdapter for CursorAdapter {
    fn target(&self) -> AdapterTarget {
        AdapterTarget::Cursor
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

        let rules_dir = project_root.join(".cursor").join("rules");

        // 1. Always-on ultra-lean core index (.cursor/rules/ptechstack-core.mdc)
        let core_body = render_rules_for_mode(
            "Cursor Rules — Ptechstack",
            ".cursor/rules",
            config,
            registry,
            options,
        );
        let core_mdc = format!(
            "---\ndescription: \"Ptechstack core repo invariants and lazy skill index for {}\"\nalwaysApply: true\n---\n\n{}",
            config.project_name.replace('"', "'"),
            core_body
        );
        let core_path = rules_dir.join("ptechstack-core.mdc");
        write_text(&core_path, &core_mdc)?;
        report.files_written.push(core_path);

        // 2. Native Progressive Disclosure per-skill .mdc rules (alwaysApply: false)
        for skill in registry.skills.values() {
            let desc = skill
                .frontmatter
                .description
                .trim()
                .replace('\\', "/")
                .replace('"', "'");
            let mode = if skill.is_read_only() {
                "read-only (do NOT modify source files)"
            } else {
                "read-write"
            };
            let mdc = format!(
                "---\ndescription: \"{desc}\"\nalwaysApply: false\n---\n\n> **Ptechstack Skill**: `{}` | **Mode**: {mode}\n\n{}\n",
                skill.name(),
                skill.body.trim()
            );
            let out_path = rules_dir.join(format!("{}.mdc", skill.name()));
            write_text(&out_path, &mdc)?;
            report.files_written.push(out_path);
        }

        Ok(report)
    }
}
