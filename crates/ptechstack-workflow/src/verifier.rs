use chrono::Utc;
use ptechstack_core::{CheckResult, EvidenceReport, ReviewVerdict};
use std::path::Path;
use std::process::Command;
use std::time::Instant;

pub struct EvidenceVerifier;

impl EvidenceVerifier {
    /// Executes shell verification commands in `cwd` and records an objective EvidenceReport.
    pub fn run_checks(
        task_id: &str,
        cwd: &Path,
        commands: &[(String, String)],
        review_verdict: Option<ReviewVerdict>,
    ) -> std::io::Result<EvidenceReport> {
        let mut checks = Vec::with_capacity(commands.len());

        for (name, cmd_str) in commands {
            let start = Instant::now();
            let output = if cfg!(target_os = "windows") {
                Command::new("powershell")
                    .args(["-NoProfile", "-Command", cmd_str])
                    .current_dir(cwd)
                    .output()?
            } else {
                Command::new("sh")
                    .args(["-c", cmd_str])
                    .current_dir(cwd)
                    .output()?
            };

            let duration_ms = start.elapsed().as_millis() as u64;
            let exit_code = output.status.code().unwrap_or(-1);
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            let combined = format!("{stdout}{stderr}");
            let excerpt: String = combined.chars().take(1000).collect();

            checks.push(CheckResult {
                name: name.clone(),
                command: cmd_str.clone(),
                exit_code,
                passed: output.status.success(),
                duration_ms,
                output_excerpt: excerpt,
            });
        }

        let tests_passed = !checks.is_empty() && checks.iter().all(|c| c.passed);

        Ok(EvidenceReport {
            task_id: task_id.to_string(),
            generated_at: Utc::now(),
            tests_passed,
            lint_passed: tests_passed,
            review_verdict,
            checks,
            notes: Vec::new(),
        })
    }
}
