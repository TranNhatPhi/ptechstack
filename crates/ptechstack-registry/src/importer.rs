use ptechstack_core::estimate_tokens;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportedSkill {
    pub name: String,
    pub title: String,
    pub description: String,
    pub category: String,
    pub read_only: bool,
    pub estimated_tokens: usize,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportPlan {
    pub source_file: PathBuf,
    pub before_tokens: usize,
    pub invariants: Vec<String>,
    pub skills: Vec<ImportedSkill>,
}

/// Parses a monolithic rules file (e.g. `CLAUDE.md`, `GEMINI.md`, `AGENTS.md`, `.cursorrules`)
/// into compact top-level invariants + lazy-loaded Universal Agent Skills (`SKILL.md`).
pub fn plan_monolithic_import(source_file: &Path, raw_markdown: &str) -> ImportPlan {
    let before_tokens = estimate_tokens(raw_markdown);
    let mut preamble_lines: Vec<String> = Vec::new();
    let mut raw_sections: Vec<(String, Vec<String>)> = Vec::new();

    let has_h2 = raw_markdown
        .lines()
        .any(|l| l.trim_start().starts_with("## "));
    let heading_prefix = if has_h2 { "## " } else { "# " };

    let mut current_title: Option<String> = None;
    let mut current_lines: Vec<String> = Vec::new();
    let mut in_code_fence = false;

    for line in raw_markdown.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
        }

        if !in_code_fence {
            if let Some(title) = trimmed.strip_prefix(heading_prefix) {
                if let Some(prev_title) = current_title.take() {
                    raw_sections.push((prev_title, std::mem::take(&mut current_lines)));
                }
                let cleaned = title.trim().trim_end_matches('#').trim().to_string();
                if !cleaned.is_empty() {
                    current_title = Some(cleaned);
                    continue;
                }
            }
        }

        if current_title.is_some() {
            current_lines.push(line.to_string());
        } else {
            preamble_lines.push(line.to_string());
        }
    }

    if let Some(last_title) = current_title.take() {
        raw_sections.push((last_title, current_lines));
    }

    // Extract short high-signal repo invariants from the preamble (at most 5 concise bullets).
    let mut invariants: Vec<String> = Vec::new();
    for line in &preamble_lines {
        let t = line.trim();
        let bullet = t
            .strip_prefix("- ")
            .or_else(|| t.strip_prefix("* "))
            .map(str::trim);
        if let Some(rule) = bullet {
            if !rule.is_empty() && rule.len() <= 160 && invariants.len() < 5 {
                invariants.push(rule.to_string());
            }
        }
    }

    // Fallback when a monolithic file (like raw .cursorrules) has no Markdown headings at all.
    if raw_sections.is_empty() && !raw_markdown.trim().is_empty() {
        let stem = source_file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("project-rules");
        raw_sections.push((
            format!("Imported {stem}"),
            raw_markdown.lines().map(ToString::to_string).collect(),
        ));
    }

    let mut used_slugs = HashSet::new();
    let mut skills = Vec::new();

    for (title, lines) in raw_sections {
        let body = lines.join("\n").trim().to_string();
        if body.is_empty() {
            continue;
        }
        let slug = unique_slug(&title, &mut used_slugs);
        let lower_title = title.to_lowercase();
        let read_only = is_likely_read_only(&lower_title);
        let category = infer_category(&lower_title, read_only);
        let description = extract_description(&title, &body);
        let estimated_tokens = estimate_tokens(&body);

        skills.push(ImportedSkill {
            name: slug,
            title,
            description,
            category,
            read_only,
            estimated_tokens,
            body,
        });
    }

    ImportPlan {
        source_file: source_file.to_path_buf(),
        before_tokens,
        invariants,
        skills,
    }
}

/// Renders an `ImportedSkill` into a strict Universal Skill Format `SKILL.md` document.
pub fn render_imported_skill_markdown(skill: &ImportedSkill) -> String {
    let escaped_desc = skill.description.replace('\\', "/").replace('"', "'");
    format!(
        "---\nname: {}\nversion: 1.0.0\ndescription: \"{}\"\ncategory: {}\nread_only: {}\ntags:\n  - imported\n---\n\n# {}\n\n{}\n",
        skill.name, escaped_desc, skill.category, skill.read_only, skill.title, skill.body
    )
}

/// Writes all extracted skills into `<registry_dir>/skills/<slug>/SKILL.md`.
pub fn write_imported_skills(registry_dir: &Path, skills: &[ImportedSkill]) -> io::Result<Vec<PathBuf>> {
    let mut written = Vec::new();
    for skill in skills {
        let dir = registry_dir.join("skills").join(&skill.name);
        fs::create_dir_all(&dir)?;
        let out = dir.join("SKILL.md");
        fs::write(&out, render_imported_skill_markdown(skill))?;
        written.push(out);
    }
    Ok(written)
}

fn unique_slug(title: &str, used: &mut HashSet<String>) -> String {
    let mut base = String::new();
    let mut prev_dash = false;
    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            base.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !base.is_empty() {
            base.push('-');
            prev_dash = true;
        }
    }
    let base = base.trim_matches('-').to_string();
    let base = if base.len() < 2 {
        "imported-skill".to_string()
    } else if base.len() > 48 {
        base[..48].trim_end_matches('-').to_string()
    } else {
        base
    };

    if used.insert(base.clone()) {
        return base;
    }
    let mut n = 2usize;
    loop {
        let candidate = format!("{base}-{n}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        n += 1;
    }
}

fn is_likely_read_only(lower_title: &str) -> bool {
    [
        "review",
        "audit",
        "security",
        "checklist",
        "read-only",
        "readonly",
        "inspect",
        "architecture",
        "planning",
    ]
    .iter()
    .any(|kw| lower_title.contains(kw))
}

fn infer_category(lower_title: &str, read_only: bool) -> String {
    if lower_title.contains("verify") || lower_title.contains("verification") {
        "verification".to_string()
    } else if lower_title.contains("test") || lower_title.contains("qa") {
        "testing".to_string()
    } else if lower_title.contains("deploy")
        || lower_title.contains("ops")
        || lower_title.contains("ci")
        || lower_title.contains("docker")
    {
        "operations".to_string()
    } else if lower_title.contains("arch")
        || lower_title.contains("design")
        || lower_title.contains("plan")
    {
        "architecture".to_string()
    } else if lower_title.contains("debug")
        || lower_title.contains("discover")
        || lower_title.contains("investigat")
    {
        "discovery".to_string()
    } else if read_only || lower_title.contains("security") || lower_title.contains("audit") {
        "review".to_string()
    } else {
        "implementation".to_string()
    }
}

fn extract_description(title: &str, body: &str) -> String {
    for line in body.lines() {
        let cleaned = line
            .trim()
            .trim_start_matches('#')
            .trim_start_matches('-')
            .trim_start_matches('*')
            .trim_start_matches('>')
            .trim();
        if cleaned.is_empty() || cleaned.starts_with("```") {
            continue;
        }
        let collapsed: String = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
        if collapsed.len() >= 12 {
            let truncated: String = collapsed.chars().take(150).collect();
            return truncated;
        }
    }
    format!("Lazy-loaded skill imported from '{title}' section.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Registry, Validator};
    use tempfile::tempdir;

    #[test]
    fn splits_monolithic_claude_md_into_valid_lazy_skills_and_invariants() {
        let monolithic = r#"# Project Engineering Rules

- Never commit API keys or .env files.
- Always run automated tests before claiming completion.

## Architecture & Module Boundaries
Keep domain models pure and isolated from HTTP handlers and database drivers.
Prefer explicit typed errors over stringly-typed failures across crates.

## Security Review Checklist
Audit every external input boundary for injection, SSRF, and path traversal.
Verify authentication headers and role-based access controls on every endpoint.

## Testing & Verification Workflow
Write deterministic unit tests for every bugfix and regression.
Capture command exit codes and output excerpts before marking work complete.
"#;

        let plan = plan_monolithic_import(Path::new("CLAUDE.md"), monolithic);
        assert_eq!(plan.invariants.len(), 2);
        assert_eq!(plan.skills.len(), 3);
        assert_eq!(plan.skills[0].name, "architecture-module-boundaries");
        assert!(plan.skills[0].read_only);
        assert_eq!(plan.skills[0].category, "architecture");
        assert_eq!(plan.skills[1].name, "security-review-checklist");
        assert!(plan.skills[1].read_only);
        assert_eq!(plan.skills[1].category, "review");
        assert_eq!(plan.skills[2].name, "testing-verification-workflow");
        assert!(!plan.skills[2].read_only);
        assert_eq!(plan.skills[2].category, "verification");

        let tmp = tempdir().unwrap();
        let written = write_imported_skills(tmp.path(), &plan.skills).unwrap();
        assert_eq!(written.len(), 3);

        // Verify all generated SKILL.md files load & pass strict Validator with 0 errors!
        let reg = Registry::load_from_dir(tmp.path()).unwrap();
        assert_eq!(reg.skills.len(), 3);
        let report = Validator::validate(&reg);
        assert!(!report.has_errors(), "Issues: {:?}", report.issues);
    }

    #[test]
    fn handles_headingless_cursorrules_gracefully() {
        let raw = "Always write strict TypeScript.\nPrefer functional components.\nUse Tailwind CSS.\n";
        let plan = plan_monolithic_import(Path::new(".cursorrules"), raw);
        assert_eq!(plan.skills.len(), 1);
        assert_eq!(plan.skills[0].name, "imported-cursorrules");
    }
}
