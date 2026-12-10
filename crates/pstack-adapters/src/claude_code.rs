use crate::traits::{
    copy_skill_directory, render_rules_for_mode, write_text, AdapterCategory, AdapterError,
    PstackAdapter, SyncOptions, SyncReport,
};
use pstack_core::{AdapterTarget, ProjectConfig};
use pstack_registry::Registry;
use serde_json::json;
use std::path::Path;

pub struct ClaudeCodeAdapter;

impl PstackAdapter for ClaudeCodeAdapter {
    fn target(&self) -> AdapterTarget {
        AdapterTarget::ClaudeCode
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

        // 1. CLAUDE.md
        let rules_path = project_root.join("CLAUDE.md");
        let rules_md = render_rules_for_mode(
            "CLAUDE.md — Universal Pstack",
            ".claude/skills",
            config,
            registry,
            options,
        );
        write_text(&rules_path, &rules_md)?;
        report.files_written.push(rules_path);

        // 2. .claude/skills/<skill>/
        let skills_root = project_root.join(".claude").join("skills");
        for skill in registry.skills.values() {
            let dest = skills_root.join(skill.name());
            let copied = copy_skill_directory(skill, &dest)?;
            report.files_written.extend(copied);
        }

        // 3. .claude/agents/ (architect, reviewer)
        let agents_root = project_root.join(".claude").join("agents");
        let reviewer_agent = agents_root.join("reviewer.md");
        write_text(
            &reviewer_agent,
            "---\nname: reviewer\ndescription: Independent read-only code reviewer governed by Universal Pstack\ntools: Read, Grep, Glob\n---\n\nFollow the `code-review` skill strictly. Never modify files during review.\n",
        )?;
        report.files_written.push(reviewer_agent);

        let architect_agent = agents_root.join("architect.md");
        write_text(
            &architect_agent,
            "---\nname: architect\ndescription: Read-only software architect producing approved implementation plans\ntools: Read, Grep, Glob\n---\n\nFollow `codebase-investigation` and `architect` skills. Require human approval before implementation.\n",
        )?;
        report.files_written.push(architect_agent);

        // 4. .claude/settings.json (hooks & safety baseline)
        let denied_commands: Vec<String> = registry
            .policies
            .values()
            .flat_map(|p| p.denied_command_patterns.iter().cloned())
            .collect();
        let settings_path = project_root.join(".claude").join("settings.json");
        let settings = json!({
            "managedBy": "universal-pstack",
            "permissions": {
                "deny": denied_commands.iter().map(|c| format!("Bash({c}*)")).collect::<Vec<_>>()
            }
        });
        let settings_json = serde_json::to_string_pretty(&settings)
            .map_err(|e| AdapterError::Serialization(e.to_string()))?;
        write_text(&settings_path, &settings_json)?;
        report.files_written.push(settings_path);

        Ok(report)
    }
}
