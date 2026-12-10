use crate::loader::Registry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationSeverity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationIssue {
    pub severity: ValidationSeverity,
    pub target: String,
    pub message: String,
}

#[derive(Debug, Default, Clone)]
pub struct ValidationReport {
    pub issues: Vec<ValidationIssue>,
}

impl ValidationReport {
    pub fn has_errors(&self) -> bool {
        self.issues
            .iter()
            .any(|i| i.severity == ValidationSeverity::Error)
    }

    pub fn error_count(&self) -> usize {
        self.issues
            .iter()
            .filter(|i| i.severity == ValidationSeverity::Error)
            .count()
    }

    pub fn warning_count(&self) -> usize {
        self.issues
            .iter()
            .filter(|i| i.severity == ValidationSeverity::Warning)
            .count()
    }
}

pub struct Validator;

impl Validator {
    pub fn validate(registry: &Registry) -> ValidationReport {
        let mut report = ValidationReport::default();

        for (name, skill) in &registry.skills {
            if !is_kebab_case(name) {
                report.issues.push(ValidationIssue {
                    severity: ValidationSeverity::Error,
                    target: format!("skill:{name}"),
                    message: "Skill name must be lowercase kebab-case (a-z, 0-9, '-')".to_string(),
                });
            }
            if let Some(dir_name) = skill.source_dir.file_name().and_then(|s| s.to_str()) {
                if dir_name != name {
                    report.issues.push(ValidationIssue {
                        severity: ValidationSeverity::Error,
                        target: format!("skill:{name}"),
                        message: format!(
                            "Directory name '{dir_name}' does not match frontmatter name '{name}'"
                        ),
                    });
                }
            }
            if skill.frontmatter.description.trim().len() < 10 {
                report.issues.push(ValidationIssue {
                    severity: ValidationSeverity::Error,
                    target: format!("skill:{name}"),
                    message: "Description must be at least 10 characters".to_string(),
                });
            }
            if skill.body.trim().is_empty() {
                report.issues.push(ValidationIssue {
                    severity: ValidationSeverity::Error,
                    target: format!("skill:{name}"),
                    message: "SKILL.md markdown body cannot be empty".to_string(),
                });
            }
        }

        for (id, wf) in &registry.workflows {
            if !is_kebab_case(id) {
                report.issues.push(ValidationIssue {
                    severity: ValidationSeverity::Error,
                    target: format!("workflow:{id}"),
                    message: "Workflow id must be lowercase kebab-case".to_string(),
                });
            }
            if wf.steps.is_empty() {
                report.issues.push(ValidationIssue {
                    severity: ValidationSeverity::Error,
                    target: format!("workflow:{id}"),
                    message: "Workflow must define at least one step".to_string(),
                });
            }
            if wf.completion.require.is_empty() {
                report.issues.push(ValidationIssue {
                    severity: ValidationSeverity::Error,
                    target: format!("workflow:{id}"),
                    message: "Workflow must declare at least one completion requirement"
                        .to_string(),
                });
            }
            for step in &wf.steps {
                if !registry.skills.contains_key(&step.skill) {
                    report.issues.push(ValidationIssue {
                        severity: ValidationSeverity::Error,
                        target: format!("workflow:{id}:step:{}", step.id),
                        message: format!(
                            "References unknown skill '{}' not present in registry",
                            step.skill
                        ),
                    });
                }
            }
        }

        if let Some(pack) = &registry.pack {
            if !is_kebab_case(&pack.id) {
                report.issues.push(ValidationIssue {
                    severity: ValidationSeverity::Error,
                    target: format!("pack:{}", pack.id),
                    message: "Pack id must be lowercase kebab-case".to_string(),
                });
            }
            for skill_id in &pack.skills {
                if !registry.skills.contains_key(skill_id) {
                    report.issues.push(ValidationIssue {
                        severity: ValidationSeverity::Error,
                        target: format!("pack:{}", pack.id),
                        message: format!("Pack lists skill '{skill_id}' which was not found"),
                    });
                }
            }
            for wf_id in &pack.workflows {
                if !registry.workflows.contains_key(wf_id) {
                    report.issues.push(ValidationIssue {
                        severity: ValidationSeverity::Error,
                        target: format!("pack:{}", pack.id),
                        message: format!("Pack lists workflow '{wf_id}' which was not found"),
                    });
                }
            }
            for pol_id in &pack.policies {
                if !registry.policies.contains_key(pol_id) {
                    report.issues.push(ValidationIssue {
                        severity: ValidationSeverity::Error,
                        target: format!("pack:{}", pack.id),
                        message: format!("Pack lists policy '{pol_id}' which was not found"),
                    });
                }
            }
        }

        report
    }
}

fn is_kebab_case(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--")
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_kebab_case() {
        assert!(is_kebab_case("code-review"));
        assert!(is_kebab_case("tdd"));
        assert!(!is_kebab_case("CodeReview"));
        assert!(!is_kebab_case("-bad"));
        assert!(!is_kebab_case("bad--name"));
    }
}
