use crate::traits::{
    render_rules_for_mode, write_text, AdapterCategory, AdapterError, PtechstackAdapter, SyncOptions,
    SyncReport,
};
use ptechstack_core::{AdapterTarget, ProjectConfig};
use ptechstack_registry::Registry;
use serde_json::json;
use std::path::Path;

pub struct ChatGptAdapter;

impl PtechstackAdapter for ChatGptAdapter {
    fn target(&self) -> AdapterTarget {
        AdapterTarget::ChatgptWeb
    }

    fn category(&self) -> AdapterCategory {
        AdapterCategory::RemoteAssistant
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
            category: "remote_assistant".to_string(),
            files_written: Vec::new(),
        };

        let out_dir = project_root.join(".ptechstack").join("chatgpt");

        // Mode A: Prompt & Skill Pack for ChatGPT Projects
        let instructions_path = out_dir.join("PROJECT_INSTRUCTIONS.md");
        let instructions = render_rules_for_mode(
            "ChatGPT Project Instructions — Ptechstack",
            ".ptechstack/chatgpt/skills",
            config,
            registry,
            options,
        );
        write_text(&instructions_path, &instructions)?;
        report.files_written.push(instructions_path);

        let mut skill_pack = String::from("# Ptechstack — ChatGPT Skill Pack\n\n");
        skill_pack.push_str(
            "Upload this document to your ChatGPT Project knowledge base so ChatGPT follows the exact same skills as Claude Code, Gemini CLI, and Codex.\n\n",
        );
        for skill in registry.skills.values() {
            skill_pack.push_str(&format!(
                "---\n\n## Skill: `{}` (v{})\n\n_{}_\n\n{}\n\n",
                skill.name(),
                skill.frontmatter.version,
                skill.frontmatter.description.trim(),
                skill.body.trim()
            ));
        }
        let skill_pack_path = out_dir.join("SKILL_PACK.md");
        write_text(&skill_pack_path, &skill_pack)?;
        report.files_written.push(skill_pack_path);

        let task_packet_path = out_dir.join("TASK_PACKET_TEMPLATE.md");
        let task_packet = r#"# Task Packet (Copy into ChatGPT)

- **Task ID**: TASK-001
- **Workflow**: feature-development
- **Role**: Planner / Architecture Advisor / Reviewer
- **Objective**: <describe goal>
- **Constraints**:
  - <list constraints>
- **Acceptance Criteria**:
  - <list measurable outcomes>

Please respond following the Ptechstack `architect` or `code-review` skill format.
"#;
        write_text(&task_packet_path, task_packet)?;
        report.files_written.push(task_packet_path);

        // Mode B: MCP Tool Manifest (for Business/Enterprise/Edu ChatGPT workspaces)
        let mcp_path = out_dir.join("mcp-manifest.json");
        let mcp = json!({
            "name": "ptechstack-mcp",
            "version": "0.4.0",
            "note": "Connect via `ptechstack mcp` (stdio) or `node adapters/chatgpt/mcp-server/index.mjs --http --port 8787` (HTTP for ChatGPT Web Business/Enterprise/Edu).",
            "tools": [
                "ptechstack.get_project_context",
                "ptechstack.search_skills",
                "ptechstack.get_workflow",
                "ptechstack.get_token_budget",
                "ptechstack.create_task",
                "ptechstack.get_task_status",
                "ptechstack.submit_review"
            ]
        });
        let mcp_json = serde_json::to_string_pretty(&mcp)
            .map_err(|e| AdapterError::Serialization(e.to_string()))?;
        write_text(&mcp_path, &mcp_json)?;
        report.files_written.push(mcp_path);

        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use crate::{adapter_for, AdapterCategory};
    use ptechstack_core::{AdapterTarget, ProjectConfig};
    use ptechstack_registry::Registry;
    use tempfile::tempdir;

    #[test]
    fn syncs_all_four_adapters_with_parity() {
        let tmp = tempdir().unwrap();
        let config = ProjectConfig::default();
        let registry = Registry::default();

        for target in AdapterTarget::all() {
            let adapter = adapter_for(target);
            let report = adapter.sync(tmp.path(), &config, &registry).unwrap();
            assert!(!report.files_written.is_empty());
            if target == AdapterTarget::ChatgptWeb {
                assert_eq!(adapter.category(), AdapterCategory::RemoteAssistant);
            } else {
                assert_eq!(adapter.category(), AdapterCategory::LocalAgent);
            }
        }

        assert!(tmp.path().join("CLAUDE.md").is_file());
        assert!(tmp.path().join("GEMINI.md").is_file());
        assert!(tmp.path().join("AGENTS.md").is_file());
        assert!(tmp
            .path()
            .join(".ptechstack/chatgpt/PROJECT_INSTRUCTIONS.md")
            .is_file());
    }
}
