use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use pstack_adapters::adapter_for;
use pstack_core::{AdapterTarget, ProjectConfig, RegistrySource, RegistrySourceKind, ReviewVerdict};
use pstack_registry::{Registry, ValidationSeverity, Validator};
use pstack_workflow::EvidenceVerifier;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use walkdir::WalkDir;

#[derive(Parser)]
#[command(
    name = "pstack",
    version,
    about = "Universal Pstack — Multi-AI Engineering Workflow CLI (Claude Code, Gemini CLI, Codex, ChatGPT Web)"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, Copy, ValueEnum)]
enum TargetArg {
    ClaudeCode,
    GeminiCli,
    Codex,
    ChatgptWeb,
}

impl From<TargetArg> for AdapterTarget {
    fn from(value: TargetArg) -> Self {
        match value {
            TargetArg::ClaudeCode => AdapterTarget::ClaudeCode,
            TargetArg::GeminiCli => AdapterTarget::GeminiCli,
            TargetArg::Codex => AdapterTarget::Codex,
            TargetArg::ChatgptWeb => AdapterTarget::ChatgptWeb,
        }
    }
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize Universal Pstack in the current project (creates pstack.yaml and .pstack/registry)
    Init {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        name: Option<String>,
        /// Optional path to a starter registry directory to seed .pstack/registry
        #[arg(long)]
        from_registry: Option<PathBuf>,
    },

    /// Install a community or private Pstack skill pack from GitHub (github:owner/repo), git URL, or local path
    Install {
        /// Pack source: github:owner/repo[@ref], https://github.com/owner/repo.git, or ./local-pack
        source: String,
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Optional subdirectory inside the pack repository containing skills/workflows/policies
        #[arg(long)]
        subdir: Option<String>,
    },

    /// Compile one-source-of-truth skills, workflows, and policies into native AI adapter files
    Sync {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Optional subset of adapters to sync (defaults to adapters listed in pstack.yaml)
        #[arg(long, value_enum)]
        target: Vec<TargetArg>,
    },

    /// Validate skills, workflows, policies, and pack manifests
    Validate {
        #[arg(long)]
        registry: Option<PathBuf>,
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },

    /// Run verification commands and write an objective EvidenceReport JSON artifact
    Verify {
        #[arg(long)]
        task: String,
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Command(s) to run in `name=command` format (e.g. --cmd "tests=cargo test")
        #[arg(long = "cmd", required = true)]
        commands: Vec<String>,
        #[arg(long)]
        review_approved: bool,
    },

    /// Scaffold a standalone GitHub-ready community Pstack library pack (pstack-pack.yaml + skills + CI)
    NewPack {
        /// Kebab-case pack name (e.g. pstack-claude-extras or pstack-rust)
        name: String,
        #[arg(long, default_value = ".")]
        output_dir: PathBuf,
    },

    /// List active skills, workflows, policies, and installed packs in a project
    List {
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init {
            path,
            name,
            from_registry,
        } => cmd_init(&path, name, from_registry),
        Commands::Install {
            source,
            path,
            subdir,
        } => cmd_install(&path, &source, subdir),
        Commands::Sync { path, target } => cmd_sync(&path, target),
        Commands::Validate { registry, path } => cmd_validate(&path, registry),
        Commands::Verify {
            task,
            path,
            commands,
            review_approved,
        } => cmd_verify(&path, &task, &commands, review_approved),
        Commands::NewPack { name, output_dir } => cmd_new_pack(&name, &output_dir),
        Commands::List { path } => cmd_list(&path),
    }
}

fn cmd_init(root: &Path, name: Option<String>, from_registry: Option<PathBuf>) -> Result<()> {
    fs::create_dir_all(root)?;
    let project_name = name.unwrap_or_else(|| {
        root.canonicalize()
            .ok()
            .and_then(|p| p.file_name().map(|s| s.to_string_lossy().to_string()))
            .unwrap_or_else(|| "my-project".to_string())
    });

    let config = ProjectConfig {
        project_name,
        ..ProjectConfig::default()
    };

    let config_path = root.join("pstack.yaml");
    if !config_path.exists() {
        let yaml = serde_yaml::to_string(&config)?;
        fs::write(&config_path, yaml)?;
        println!("Created {}", config_path.display());
    } else {
        println!("Found existing {}", config_path.display());
    }

    let reg_dir = root.join(&config.registry_dir);
    fs::create_dir_all(reg_dir.join("skills"))?;
    fs::create_dir_all(reg_dir.join("workflows"))?;
    fs::create_dir_all(reg_dir.join("policies"))?;

    if let Some(src) = from_registry {
        copy_dir_recursive(&src, &reg_dir)?;
        println!("Seeded registry from {}", src.display());
    }

    println!(
        "Universal Pstack initialized! Next: run `pstack install github:<owner>/<pack>` or `pstack sync`."
    );
    Ok(())
}

fn cmd_install(root: &Path, source: &str, subdir: Option<String>) -> Result<()> {
    let mut config = load_or_default_config(root)?;
    let (kind, pack_name, location, git_url, git_ref) = parse_pack_source(source)?;

    let packs_dir = root.join(".pstack").join("packs");
    fs::create_dir_all(&packs_dir)?;
    let dest = packs_dir.join(&pack_name);

    if dest.exists() {
        fs::remove_dir_all(&dest)?;
    }

    match kind {
        RegistrySourceKind::Local => {
            let src_path = PathBuf::from(&location);
            if !src_path.is_dir() {
                bail!("Local pack directory not found: {}", src_path.display());
            }
            copy_dir_recursive(&src_path, &dest)?;
        }
        RegistrySourceKind::Github | RegistrySourceKind::GitUrl => {
            let url = git_url.expect("git url must be resolved");
            let mut cmd = Command::new("git");
            cmd.arg("clone").arg("--depth").arg("1");
            if let Some(ref_name) = git_ref {
                cmd.arg("--branch").arg(ref_name);
            }
            cmd.arg(&url).arg(&dest);
            let status = cmd
                .status()
                .with_context(|| format!("Failed to invoke git clone for {url}"))?;
            if !status.success() {
                bail!("git clone failed for {url} with exit status {status}");
            }
            // Strip .git folder so installed pack is clean vendored data
            let git_meta = dest.join(".git");
            if git_meta.exists() {
                let _ = fs::remove_dir_all(&git_meta);
            }
        }
    }

    // Security gate: validate third-party pack before registering it.
    let load_root = match &subdir {
        Some(sub) => dest.join(sub),
        None => dest.clone(),
    };
    let pack_registry = Registry::load_from_dir(&load_root)
        .with_context(|| format!("Failed to load installed pack at {}", load_root.display()))?;
    let report = Validator::validate(&pack_registry);
    if report.has_errors() {
        let _ = fs::remove_dir_all(&dest);
        for issue in &report.issues {
            eprintln!("[{:?}] {} — {}", issue.severity, issue.target, issue.message);
        }
        bail!(
            "Rejected pack '{}' due to {} validation error(s). Removed downloaded files.",
            pack_name,
            report.error_count()
        );
    }

    config.installed_packs.retain(|p| p.name != pack_name);
    config.installed_packs.push(RegistrySource {
        name: pack_name.clone(),
        kind,
        location,
        subdir,
    });

    let config_path = root.join("pstack.yaml");
    fs::write(&config_path, serde_yaml::to_string(&config)?)?;

    println!(
        "Installed pack '{}' ({} skills, {} workflows, {} policies). Run `pstack sync` to compile to AI adapters.",
        pack_name,
        pack_registry.skills.len(),
        pack_registry.workflows.len(),
        pack_registry.policies.len()
    );
    Ok(())
}

fn cmd_sync(root: &Path, target_override: Vec<TargetArg>) -> Result<()> {
    let config = load_or_default_config(root)?;
    let registry = load_merged_registry(root, &config)?;

    let validation = Validator::validate(&registry);
    if validation.has_errors() {
        for issue in &validation.issues {
            eprintln!("[{:?}] {} — {}", issue.severity, issue.target, issue.message);
        }
        bail!(
            "Cannot sync: registry has {} validation error(s).",
            validation.error_count()
        );
    }

    let targets: Vec<AdapterTarget> = if target_override.is_empty() {
        config.adapters.clone()
    } else {
        target_override.into_iter().map(Into::into).collect()
    };

    for target in targets {
        let adapter = adapter_for(target);
        let report = adapter.sync(root, &config, &registry)?;
        println!(
            "Synced {} ({}) -> {} file(s)",
            report.target,
            report.category,
            report.files_written.len()
        );
    }

    Ok(())
}

fn cmd_validate(root: &Path, registry_override: Option<PathBuf>) -> Result<()> {
    let registry = if let Some(dir) = registry_override {
        Registry::load_from_dir(&dir)?
    } else {
        let config = load_or_default_config(root)?;
        load_merged_registry(root, &config)?
    };

    let report = Validator::validate(&registry);
    for issue in &report.issues {
        let label = match issue.severity {
            ValidationSeverity::Error => "ERROR",
            ValidationSeverity::Warning => "WARN",
        };
        println!("[{label}] {} — {}", issue.target, issue.message);
    }

    if report.has_errors() {
        bail!(
            "Validation failed with {} error(s) and {} warning(s).",
            report.error_count(),
            report.warning_count()
        );
    }

    println!(
        "Validation passed! ({} skills, {} workflows, {} policies, {} warnings)",
        registry.skills.len(),
        registry.workflows.len(),
        registry.policies.len(),
        report.warning_count()
    );
    Ok(())
}

fn cmd_verify(
    root: &Path,
    task_id: &str,
    commands: &[String],
    review_approved: bool,
) -> Result<()> {
    let mut parsed_cmds = Vec::new();
    for raw in commands {
        if let Some((name, cmd)) = raw.split_once('=') {
            parsed_cmds.push((name.trim().to_string(), cmd.trim().to_string()));
        } else {
            parsed_cmds.push(("check".to_string(), raw.trim().to_string()));
        }
    }

    let verdict = if review_approved {
        Some(ReviewVerdict::Approved)
    } else {
        None
    };

    let report = EvidenceVerifier::run_checks(task_id, root, &parsed_cmds, verdict)?;
    let evidence_dir = root.join(".pstack").join("evidence");
    fs::create_dir_all(&evidence_dir)?;
    let out_file = evidence_dir.join(format!("{task_id}.json"));
    fs::write(&out_file, serde_json::to_string_pretty(&report)?)?;

    println!(
        "Evidence written to {} (tests_passed={}, checks={})",
        out_file.display(),
        report.tests_passed,
        report.checks.len()
    );

    if !report.tests_passed {
        bail!("One or more verification checks failed.");
    }
    Ok(())
}

fn cmd_new_pack(name: &str, output_dir: &Path) -> Result<()> {
    let pack_dir = output_dir.join(name);
    fs::create_dir_all(pack_dir.join("skills").join("example-skill").join("references"))?;
    fs::create_dir_all(pack_dir.join("workflows"))?;
    fs::create_dir_all(pack_dir.join("policies"))?;
    fs::create_dir_all(pack_dir.join(".github").join("workflows"))?;

    let manifest = format!(
        r#"id: {name}
name: {name}
version: 0.1.0
description: Custom Universal Pstack community library pack ({name})
author: your-github-handle
license: MIT
category: general
compatible_adapters:
  - claude-code
  - gemini-cli
  - codex
  - chatgpt-web
skills:
  - example-skill
workflows:
  - example-workflow
policies:
  - pack-safety
"#
    );
    fs::write(pack_dir.join("pstack-pack.yaml"), manifest)?;

    let skill_md = r#"---
name: example-skill
version: 0.1.0
description: Starter skill included in your custom Universal Pstack library pack.
category: implementation
read_only: false
tags:
  - starter
---

# Objective

Describe the exact engineering capability this skill standardizes across Claude Code, Gemini CLI, Codex, and ChatGPT Web.

# Process

1. Inspect relevant project files and constraints.
2. Execute the domain-specific engineering procedure.
3. Produce verifiable outputs and tests.

# Constraints

- Keep changes minimal and scoped to the task contract.
"#;
    fs::write(
        pack_dir.join("skills").join("example-skill").join("SKILL.md"),
        skill_md,
    )?;

    let workflow_yaml = r#"id: example-workflow
version: 0.1.0
title: Example Custom Workflow
description: Demonstrates how a custom library pack bundles reusable workflows.

steps:
  - id: run-example
    skill: example-skill
    role: developer

completion:
  require:
    - tests_passed
    - evidence_recorded
"#;
    fs::write(
        pack_dir.join("workflows").join("example-workflow.yaml"),
        workflow_yaml,
    )?;

    let policy_yaml = r#"id: pack-safety
version: 0.1.0
description: Baseline guardrails bundled with this custom Pstack pack.
rules:
  forbid_secrets_in_project_files: true
  require_read_only_for_reviewers: true
  allow_auto_deploy_production: false
  allow_auto_merge_pr: false
protected_paths:
  - ".env"
  - ".env.*"
denied_command_patterns:
  - "DROP DATABASE"
"#;
    fs::write(
        pack_dir.join("policies").join("pack-safety.yaml"),
        policy_yaml,
    )?;

    let readme = format!(
        r#"# {name}

A community library pack for **[Universal Pstack](https://github.com/universal-pstack/universal-pstack)** — compatible with Claude Code, Gemini CLI, Codex, and ChatGPT Web.

## Install

```bash
pstack install github:<your-org>/{name}
pstack sync
```

## Included Contents

- **Skills**: `example-skill`
- **Workflows**: `example-workflow`
- **Policies**: `pack-safety`
"#
    );
    fs::write(pack_dir.join("README.md"), readme)?;

    println!(
        "Created custom Pstack library pack at {}.\nPush it to GitHub and anyone can install it via: pstack install github:<you>/{}",
        pack_dir.display(),
        name
    );
    Ok(())
}

fn cmd_list(root: &Path) -> Result<()> {
    let config = load_or_default_config(root)?;
    let registry = load_merged_registry(root, &config)?;

    println!("Project: {}", config.project_name);
    println!("Installed packs ({}):", config.installed_packs.len());
    for pack in &config.installed_packs {
        println!("  - {} ({:?}: {})", pack.name, pack.kind, pack.location);
    }

    println!("Skills ({}):", registry.skills.len());
    for skill in registry.skills.values() {
        println!(
            "  - {} (v{}, read_only={})",
            skill.name(),
            skill.frontmatter.version,
            skill.is_read_only()
        );
    }

    println!("Workflows ({}):", registry.workflows.len());
    for wf in registry.workflows.values() {
        println!("  - {} (v{}, {} steps)", wf.id, wf.version, wf.steps.len());
    }

    println!("Policies ({}):", registry.policies.len());
    for pol in registry.policies.values() {
        println!("  - {} (v{})", pol.id, pol.version);
    }

    Ok(())
}

fn load_or_default_config(root: &Path) -> Result<ProjectConfig> {
    let config_path = root.join("pstack.yaml");
    if config_path.is_file() {
        let raw = fs::read_to_string(&config_path)?;
        let cfg: ProjectConfig = serde_yaml::from_str(&raw)?;
        Ok(cfg)
    } else {
        Ok(ProjectConfig::default())
    }
}

fn load_merged_registry(root: &Path, config: &ProjectConfig) -> Result<Registry> {
    let mut merged = Registry::default();

    // 1. Load installed community/private packs first
    for pack in &config.installed_packs {
        let pack_root = root.join(".pstack").join("packs").join(&pack.name);
        let effective = match &pack.subdir {
            Some(sub) => pack_root.join(sub),
            None => pack_root,
        };
        if effective.is_dir() {
            let loaded = Registry::load_from_dir(&effective)?;
            merged.merge(loaded);
        }
    }

    // 2. Load project-local registry last (allows project-specific overrides)
    let local_reg = root.join(&config.registry_dir);
    if local_reg.is_dir() {
        let loaded = Registry::load_from_dir(&local_reg)?;
        merged.merge(loaded);
    }

    Ok(merged)
}

fn parse_pack_source(
    source: &str,
) -> Result<(
    RegistrySourceKind,
    String,
    String,
    Option<String>,
    Option<String>,
)> {
    if let Some(rest) = source.strip_prefix("github:") {
        let (repo_part, git_ref) = match rest.split_once('@') {
            Some((r, branch)) => (r, Some(branch.to_string())),
            None => (rest, None),
        };
        let parts: Vec<&str> = repo_part.split('/').collect();
        if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
            bail!("Invalid GitHub pack syntax '{source}'. Expected github:owner/repo[@ref]");
        }
        let name = parts[1].trim_end_matches(".git").to_string();
        let url = format!("https://github.com/{}/{}.git", parts[0], name);
        return Ok((
            RegistrySourceKind::Github,
            name,
            source.to_string(),
            Some(url),
            git_ref,
        ));
    }

    if source.starts_with("https://") || source.starts_with("git@") {
        let name = source
            .rsplit('/')
            .next()
            .unwrap_or("custom-pack")
            .trim_end_matches(".git")
            .to_string();
        return Ok((
            RegistrySourceKind::GitUrl,
            name,
            source.to_string(),
            Some(source.to_string()),
            None,
        ));
    }

    let path = PathBuf::from(source);
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "local-pack".to_string());
    Ok((
        RegistrySourceKind::Local,
        name,
        source.to_string(),
        None,
        None,
    ))
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    for entry in WalkDir::new(src).into_iter().filter_map(Result::ok) {
        let rel = entry.path().strip_prefix(src)?;
        if rel.as_os_str().is_empty() {
            continue;
        }
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target)?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}
