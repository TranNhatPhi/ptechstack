use anyhow::{anyhow, bail, Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use ptechstack_adapters::{adapter_for, discover_custom_adapters, SyncOptions};
use ptechstack_core::{
    AdapterTarget, ProjectConfig, RegistrySource, RegistrySourceKind, ReviewVerdict, TaskContract,
    TaskRun, TaskState, WorkflowTier,
};
use ptechstack_eval::EvaluationEngine;
use ptechstack_mcp::McpServer;
use ptechstack_policy::{RbacAction, RbacEnforcer, WorkspaceRole};
use ptechstack_registry::{
    audit_pack_dir, generate_ed25519_keypair, load_marketplace_index, plan_monolithic_import,
    search_marketplace, sign_pack_dir, sign_pack_dir_ed25519, verify_pack_dir_with_keys,
    write_imported_skills, write_pack_signature, AuditSeverity, MarketplaceIndex, Registry,
    ValidationSeverity, Validator,
};
use ptechstack_workflow::{
    build_handoff_packet, detect_git_head_sha, render_handoff_markdown, save_handoff_packet,
    BudgetAnalyzer, ContextPacker, Coordinator, EvidenceVerifier, TaskStore, TelemetryLogger,
    WorkflowEngine, WorktreeManager,
};
use serde_json::json;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use walkdir::WalkDir;

const DEFAULT_REMOTE_MARKETPLACE_URL: &str =
    "https://raw.githubusercontent.com/TranNhatPhi/ptechstack/main/marketplace/index.json";

#[derive(Parser)]
#[command(
    name = "ptechstack",
    version,
    about = "Ptechstack — Multi-AI Engineering Workflow CLI (Claude, Gemini, Codex, ChatGPT, Cursor, Copilot, Windsurf + Custom Adapters)"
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
    Cursor,
    Copilot,
    Windsurf,
}

impl From<TargetArg> for AdapterTarget {
    fn from(value: TargetArg) -> Self {
        match value {
            TargetArg::ClaudeCode => AdapterTarget::ClaudeCode,
            TargetArg::GeminiCli => AdapterTarget::GeminiCli,
            TargetArg::Codex => AdapterTarget::Codex,
            TargetArg::ChatgptWeb => AdapterTarget::ChatgptWeb,
            TargetArg::Cursor => AdapterTarget::Cursor,
            TargetArg::Copilot => AdapterTarget::Copilot,
            TargetArg::Windsurf => AdapterTarget::Windsurf,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum StateArg {
    Planning,
    WaitingApproval,
    Implementing,
    Testing,
    Reviewing,
    Verifying,
    Completed,
    Blocked,
    Failed,
    Cancelled,
    NeedsRevision,
    Paused,
}

impl From<StateArg> for TaskState {
    fn from(value: StateArg) -> Self {
        match value {
            StateArg::Planning => TaskState::Planning,
            StateArg::WaitingApproval => TaskState::WaitingApproval,
            StateArg::Implementing => TaskState::Implementing,
            StateArg::Testing => TaskState::Testing,
            StateArg::Reviewing => TaskState::Reviewing,
            StateArg::Verifying => TaskState::Verifying,
            StateArg::Completed => TaskState::Completed,
            StateArg::Blocked => TaskState::Blocked,
            StateArg::Failed => TaskState::Failed,
            StateArg::Cancelled => TaskState::Cancelled,
            StateArg::NeedsRevision => TaskState::NeedsRevision,
            StateArg::Paused => TaskState::Paused,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum TierArg {
    Quick,
    Standard,
    Strict,
}

impl From<TierArg> for WorkflowTier {
    fn from(value: TierArg) -> Self {
        match value {
            TierArg::Quick => WorkflowTier::Quick,
            TierArg::Standard => WorkflowTier::Standard,
            TierArg::Strict => WorkflowTier::Strict,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum RoleArg {
    Owner,
    Admin,
    Developer,
    Reviewer,
    Viewer,
}

impl From<RoleArg> for WorkspaceRole {
    fn from(value: RoleArg) -> Self {
        match value {
            RoleArg::Owner => WorkspaceRole::Owner,
            RoleArg::Admin => WorkspaceRole::Admin,
            RoleArg::Developer => WorkspaceRole::Developer,
            RoleArg::Reviewer => WorkspaceRole::Reviewer,
            RoleArg::Viewer => WorkspaceRole::Viewer,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum RbacActionArg {
    View,
    CreateTask,
    SyncAdapters,
    SubmitReview,
    ApproveTask,
    ManagePacks,
    ManageWorkspace,
}

impl From<RbacActionArg> for RbacAction {
    fn from(value: RbacActionArg) -> Self {
        match value {
            RbacActionArg::View => RbacAction::ViewResults,
            RbacActionArg::CreateTask => RbacAction::CreateTask,
            RbacActionArg::SyncAdapters => RbacAction::SyncAdapters,
            RbacActionArg::SubmitReview => RbacAction::SubmitReview,
            RbacActionArg::ApproveTask => RbacAction::ApproveTask,
            RbacActionArg::ManagePacks => RbacAction::ManagePacks,
            RbacActionArg::ManageWorkspace => RbacAction::ManageWorkspace,
        }
    }
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize Ptechstack in the current project (creates ptechstack.yaml and .ptechstack/registry)
    Init {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        name: Option<String>,
        /// Optional path to a starter registry directory to seed .ptechstack/registry
        #[arg(long)]
        from_registry: Option<PathBuf>,
    },

    /// Install a community or official Ptechstack skill pack (e.g. `ptechstack add claude`, `nextjs`, `rust`, `core`, or `github:owner/repo`)
    #[command(visible_alias = "add")]
    Install {
        /// Pack alias/id from marketplace/index.json, github:owner/repo[@ref], git URL, or ./local-pack
        source: String,
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Optional subdirectory inside the pack repository containing skills/workflows/policies
        #[arg(long)]
        subdir: Option<String>,
        /// Skip static security audit / SemVer compatibility failure gate (not recommended)
        #[arg(long)]
        force: bool,
        /// Do not recursively install declared pack dependencies
        #[arg(long)]
        no_deps: bool,
    },

    /// Compile one-source-of-truth skills, workflows, and policies into native AI adapter files
    Sync {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Optional subset of adapters to sync (defaults to adapters listed in ptechstack.yaml)
        #[arg(long, value_enum)]
        target: Vec<TargetArg>,
        /// Emit compact Progressive Disclosure root files (default, minimizes always-on token burn)
        #[arg(long)]
        compact: bool,
        /// Emit verbose root rule files instead of compact Progressive Disclosure index
        #[arg(long)]
        full: bool,
    },

    /// Analyze always-on token overhead vs lazy-loaded skills and report Progressive Disclosure savings
    Budget {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Warn when any always-on rule file (CLAUDE.md, GEMINI.md, AGENTS.md) exceeds this token count
        #[arg(long, default_value_t = 800)]
        max_always_on: usize,
        /// Print machine-readable JSON output
        #[arg(long)]
        json: bool,
    },

    /// Build a strictly token-bounded Markdown context pack for a task (prevents context bloat)
    ContextPack {
        #[arg(long)]
        task: String,
        #[arg(long, default_value_t = 3500)]
        max_tokens: usize,
        #[arg(long, default_value = ".")]
        path: PathBuf,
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

    /// Manage task contracts, approval gates, agent assignments, and verifiable lifecycle states
    Task {
        #[command(subcommand)]
        action: TaskAction,
    },

    /// Manage isolated Git worktrees for multi-agent execution
    Worktree {
        #[command(subcommand)]
        action: WorktreeAction,
    },

    /// Scaffold a standalone GitHub-ready community Ptechstack library pack (ptechstack-pack.yaml + skills + CI)
    NewPack {
        /// Kebab-case pack name (e.g. ptechstack-claude-extras or ptechstack-rust)
        name: String,
        #[arg(long, default_value = ".")]
        output_dir: PathBuf,
    },

    /// List active skills, workflows, policies, and installed packs in a project
    List {
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },

    /// Start the built-in Model Context Protocol (MCP) JSON-RPC 2.0 server (stdio by default, or --http for ChatGPT Web / remote clients)
    Mcp {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Serve MCP over HTTP (GET /health, GET /.well-known/mcp.json, POST /mcp)
        #[arg(long)]
        http: bool,
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 8787)]
        port: u16,
    },

    /// Run 4-dimension Evaluation Benchmark (Token, Evidence, Policy, Cross-AI Parity) — usable as CI gate
    Eval {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        task: Option<String>,
        /// Optional minimum score (0-100); exits non-zero if score is below threshold
        #[arg(long)]
        min_score: Option<u32>,
        #[arg(long)]
        json: bool,
    },

    /// Inspect structured OTel execution traces and governance audit logs (.ptechstack/telemetry/)
    Audit {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value_t = 20)]
        limit: usize,
        #[arg(long)]
        json: bool,
    },

    /// Check workspace RBAC permissions (Owner, Admin, Developer, Reviewer, Viewer)
    Rbac {
        #[arg(long, value_enum)]
        role: RoleArg,
        #[arg(long, value_enum)]
        action: RbacActionArg,
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },

    /// Export OpenTelemetry OTLP/JSON traces (.ptechstack/telemetry/traces.jsonl -> OTLP resourceSpans)
    Telemetry {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value_t = 100)]
        limit: usize,
        /// Optional output file path (prints to stdout when omitted)
        #[arg(long)]
        out: Option<PathBuf>,
    },

    /// Diagnose workspace setup, token overhead, adapter parity, and auto-fix toward Grade A (100/100)
    Doctor {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Automatically initialize missing config and run compact Progressive Disclosure sync
        #[arg(long)]
        fix: bool,
        #[arg(long)]
        json: bool,
    },

    /// Generate an Ed25519 asymmetric publisher keypair for signing public Marketplace packs
    Keygen {
        /// Optional key identifier (defaults to ed25519:<pubkey-prefix>)
        #[arg(long)]
        key_id: Option<String>,
        /// Optional directory to write publisher.key (private) & publisher.pub (public)
        #[arg(long)]
        out_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },

    /// Cryptographically sign a Ptechstack community pack (Ed25519 asymmetric or HMAC-SHA256 + Merkle SHA-256)
    Sign {
        #[arg(long, default_value = ".")]
        pack: PathBuf,
        /// Ed25519 64-char hex private key (or PTECHSTACK_ED25519_PRIVATE_KEY env var) — recommended for public Marketplace
        #[arg(long)]
        private_key: Option<String>,
        /// Symmetric HMAC-SHA256 signing key (falls back to PTECHSTACK_SIGNING_KEY env var)
        #[arg(long)]
        key: Option<String>,
        /// Optional key identifier recorded in ptechstack-pack.sig.json
        #[arg(long)]
        key_id: Option<String>,
    },

    /// Verify a signed Ptechstack community pack (Ed25519 public key or HMAC-SHA256 + Merkle SHA-256)
    VerifyPack {
        #[arg(long, default_value = ".")]
        pack: PathBuf,
        /// Publisher Ed25519 64-char hex public key (or PTECHSTACK_ED25519_PUBLIC_KEY env var)
        #[arg(long)]
        public_key: Option<String>,
        /// Symmetric HMAC-SHA256 signing key (falls back to PTECHSTACK_SIGNING_KEY env var)
        #[arg(long)]
        key: Option<String>,
        /// Fail if no cryptographic key is supplied to verify signature
        #[arg(long)]
        require_key: bool,
        #[arg(long)]
        json: bool,
    },

    /// Import an existing monolithic CLAUDE.md / GEMINI.md / AGENTS.md / .cursorrules into lazy-loaded skills and show Before/After token savings
    Import {
        /// Path to the existing monolithic rule file (e.g. CLAUDE.md or .cursorrules)
        file: PathBuf,
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Preview extracted skills and estimated token savings without modifying any files
        #[arg(long)]
        dry_run: bool,
        /// Extract skills into .ptechstack/registry without overwriting root adapter files yet
        #[arg(long)]
        no_sync: bool,
        #[arg(long)]
        json: bool,
    },

    /// Build a typed, token-bounded cross-AI handoff packet (goal, pinned commit SHA, check results, next action)
    Handoff {
        #[arg(long)]
        task: String,
        #[arg(long, default_value = "claude-code")]
        from: String,
        #[arg(long, default_value = "gemini-cli")]
        to: String,
        #[arg(long, default_value_t = 2000)]
        max_tokens: usize,
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },

    /// Browse and search the open Community Marketplace Registry (local embedded index, or --remote live from GitHub/custom URL)
    Marketplace {
        /// Optional search query (matches pack id, alias, author, tag, category, or skill)
        query: Option<String>,
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Fetch the latest live marketplace/index.json over HTTPS TLS and cache locally
        #[arg(long)]
        remote: bool,
        /// Custom HTTPS marketplace index URL (implies --remote)
        #[arg(long)]
        registry_url: Option<String>,
        #[arg(long)]
        json: bool,
    },

    /// Static security, symlink, secret-leak & SemVer compatibility audit for any Community Pack directory
    AuditPack {
        #[arg(long, default_value = ".")]
        pack: PathBuf,
        #[arg(long)]
        json: bool,
    },

    /// List all 7 built-in AI adapters and any discovered declarative custom adapters (.ptechstack/adapters/*.yaml)
    Adapters {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum TaskAction {
    /// Create a new Task Contract in .ptechstack/runs/<id>.json
    Create {
        #[arg(long)]
        id: String,
        #[arg(long)]
        title: String,
        #[arg(long)]
        objective: String,
        /// Adaptive ceremony tier: quick (tdd->verify), standard (full feature loop), strict (+security audit)
        #[arg(long, value_enum, default_value_t = TierArg::Standard)]
        tier: TierArg,
        /// Optional explicit workflow id override (defaults to tier's workflow)
        #[arg(long)]
        workflow: Option<String>,
        #[arg(long = "constraint")]
        constraints: Vec<String>,
        #[arg(long = "criteria")]
        acceptance_criteria: Vec<String>,
        #[arg(long = "verify")]
        verification: Vec<String>,
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },

    /// Assign an agent role/provider (enforces independent reviewer across providers)
    Assign {
        #[arg(long)]
        id: String,
        #[arg(long)]
        role: String,
        /// Provider (defaults to Coordinator's recommended provider for the role)
        #[arg(long)]
        provider: Option<String>,
        /// Also provision an isolated Git worktree on branch ptechstack/<id>/<role>
        #[arg(long)]
        isolate: bool,
        /// Override independent reviewer check (same provider as developer)
        #[arg(long)]
        allow_same_provider: bool,
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },

    /// Record human approval for the task's architecture/implementation plan
    Approve {
        #[arg(long)]
        id: String,
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },

    /// Advance task state through WorkflowEngine (enforces approval & evidence gates)
    Advance {
        #[arg(long)]
        id: String,
        #[arg(long, value_enum)]
        to: StateArg,
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },

    /// Inspect a single task or list all tasks under .ptechstack/runs/
    Status {
        #[arg(long)]
        id: Option<String>,
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },

    /// Generate a Markdown Task Packet ready to pass to Claude Code, Gemini CLI, Codex, or ChatGPT Web
    Packet {
        #[arg(long)]
        id: String,
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
}

#[derive(Subcommand)]
enum WorktreeAction {
    /// Create an isolated Git worktree for a task and role
    Create {
        #[arg(long)]
        task: String,
        #[arg(long)]
        role: String,
        #[arg(long)]
        base: Option<String>,
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },

    /// List active Git worktrees
    List {
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },

    /// Remove a task/role Git worktree
    Remove {
        #[arg(long)]
        task: String,
        #[arg(long)]
        role: String,
        #[arg(long)]
        force: bool,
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
            force,
            no_deps,
        } => {
            let mut visited = HashSet::new();
            cmd_install_recursive(&path, &source, subdir, force, no_deps, &mut visited)
        }
        Commands::Sync {
            path,
            target,
            compact: _,
            full,
        } => {
            let options = SyncOptions { compact: !full };
            cmd_sync(&path, target, &options)
        }
        Commands::Budget {
            path,
            max_always_on,
            json,
        } => cmd_budget(&path, max_always_on, json),
        Commands::ContextPack {
            task,
            max_tokens,
            path,
        } => cmd_context_pack(&path, &task, max_tokens),
        Commands::Validate { registry, path } => cmd_validate(&path, registry),
        Commands::Verify {
            task,
            path,
            commands,
            review_approved,
        } => cmd_verify(&path, &task, &commands, review_approved),
        Commands::Task { action } => cmd_task(action),
        Commands::Worktree { action } => cmd_worktree(action),
        Commands::NewPack { name, output_dir } => cmd_new_pack(&name, &output_dir),
        Commands::List { path } => cmd_list(&path),
        Commands::Mcp {
            path,
            http,
            host,
            port,
        } => {
            let server = McpServer::new(path);
            if http {
                server.serve_http(&host, port)?;
            } else {
                server.serve_stdio()?;
            }
            Ok(())
        }
        Commands::Eval {
            path,
            task,
            min_score,
            json,
        } => cmd_eval(&path, task.as_deref(), min_score, json),
        Commands::Audit { path, limit, json } => cmd_audit(&path, limit, json),
        Commands::Rbac { role, action, path } => cmd_rbac(&path, role.into(), action.into()),
        Commands::Telemetry { path, limit, out } => cmd_telemetry(&path, limit, out),
        Commands::Doctor { path, fix, json } => cmd_doctor(&path, fix, json),
        Commands::Keygen {
            key_id,
            out_dir,
            json,
        } => cmd_keygen(key_id, out_dir, json),
        Commands::Sign {
            pack,
            private_key,
            key,
            key_id,
        } => cmd_sign_pack(&pack, private_key, key, key_id),
        Commands::VerifyPack {
            pack,
            public_key,
            key,
            require_key,
            json,
        } => cmd_verify_pack(&pack, public_key, key, require_key, json),
        Commands::Import {
            file,
            path,
            dry_run,
            no_sync,
            json,
        } => cmd_import(&path, &file, dry_run, no_sync, json),
        Commands::Handoff {
            task,
            from,
            to,
            max_tokens,
            path,
            json,
        } => cmd_handoff(&path, &task, &from, &to, max_tokens, json),
        Commands::Marketplace {
            query,
            path,
            remote,
            registry_url,
            json,
        } => cmd_marketplace(
            &path,
            query.as_deref().unwrap_or(""),
            remote || registry_url.is_some(),
            registry_url.as_deref(),
            json,
        ),
        Commands::AuditPack { pack, json } => cmd_audit_pack(&pack, json),
        Commands::Adapters { path, json } => cmd_adapters(&path, json),
    }
}

fn cmd_task(action: TaskAction) -> Result<()> {
    match action {
        TaskAction::Create {
            id,
            title,
            objective,
            tier,
            workflow,
            constraints,
            acceptance_criteria,
            verification,
            path,
        } => {
            let config = load_or_default_config(&path)?;
            let store = TaskStore::new(&path);
            let wf_tier: WorkflowTier = tier.into();
            let chosen_workflow =
                workflow.unwrap_or_else(|| wf_tier.default_workflow_id().to_string());
            let mut final_constraints = constraints;
            if wf_tier == WorkflowTier::Strict {
                final_constraints.push(
                    "Strict tier: mandatory independent security review and full evidence gate"
                        .to_string(),
                );
            }
            let criteria = if acceptance_criteria.is_empty() {
                vec!["All acceptance criteria verified with automated tests".to_string()]
            } else {
                acceptance_criteria
            };
            let verif = if verification.is_empty() {
                match wf_tier {
                    WorkflowTier::Quick => vec!["unit_tests".to_string()],
                    WorkflowTier::Standard => {
                        vec!["unit_tests".to_string(), "code_review".to_string()]
                    }
                    WorkflowTier::Strict => vec![
                        "unit_tests".to_string(),
                        "integration_tests".to_string(),
                        "security_review".to_string(),
                    ],
                }
            } else {
                verification
            };

            let contract = TaskContract {
                task_id: id.clone(),
                project_id: config.project_name,
                workflow_id: Some(chosen_workflow),
                title,
                objective,
                pinned_commit_sha: detect_git_head_sha(&path),
                constraints: final_constraints,
                acceptance_criteria: criteria,
                verification: verif,
            };
            let run = TaskRun::new(contract);
            let saved = store.save(&run)?;
            let packet = store.write_task_packet(&run)?;
            println!(
                "Created task '{}' (state: {:?})\n  Run file: {}\n  Task packet: {}",
                id,
                run.state,
                saved.display(),
                packet.display()
            );
            Ok(())
        }

        TaskAction::Assign {
            id,
            role,
            provider,
            isolate,
            allow_same_provider,
            path,
        } => {
            let store = TaskStore::new(&path);
            let mut run = store.load(&id)?;
            let chosen_provider = provider
                .unwrap_or_else(|| Coordinator::recommended_provider(&role).to_string());

            let mut assignment = Coordinator::assign(
                &mut run,
                &role,
                &chosen_provider,
                None,
                None,
                allow_same_provider,
            )?;

            if isolate {
                let info = WorktreeManager::create(&path, &id, &role, None)
                    .map_err(|e| anyhow!(e))?;
                assignment.branch = Some(info.branch.clone());
                assignment.worktree_path = Some(info.path.clone());
                if let Some(stored) = run.assignments.iter_mut().find(|a| a.role == role) {
                    stored.branch = Some(info.branch);
                    stored.worktree_path = Some(info.path);
                }
            }
            store.save(&run)?;
            store.write_task_packet(&run)?;

            println!(
                "Assigned role '{}' -> '{}' (read_only={}) for task '{}'",
                assignment.role, assignment.provider, assignment.read_only, id
            );
            if let Some(wt) = assignment.worktree_path {
                println!(
                    "  Isolated worktree: {} (branch: {})",
                    wt.display(),
                    assignment.branch.unwrap_or_default()
                );
            }
            Ok(())
        }

        TaskAction::Approve { id, path } => {
            let store = TaskStore::new(&path);
            let mut run = store.load(&id)?;
            WorkflowEngine::approve_plan(&mut run);
            store.save(&run)?;
            store.write_task_packet(&run)?;
            let _ = TelemetryLogger::new(&path).record_audit(
                "human",
                "reviewer",
                "approve_plan",
                &id,
                "allowed",
                "Human approved implementation plan via CLI",
            );
            println!("Approved implementation plan for task '{}'.", id);
            Ok(())
        }

        TaskAction::Advance { id, to, path } => {
            let config = load_or_default_config(&path)?;
            let registry = load_merged_registry(&path, &config)?;
            let store = TaskStore::new(&path);
            let mut run = store.load(&id)?;

            let wf_id = run
                .contract
                .workflow_id
                .as_deref()
                .unwrap_or("feature-development");
            let workflow = registry.workflows.get(wf_id).ok_or_else(|| {
                anyhow!(
                    "Workflow '{}' not found in registry. Run `ptechstack list` or install the core registry.",
                    wf_id
                )
            })?;

            let evidence = store.load_evidence(&id)?;
            let target_state: TaskState = to.into();
            let prev_state = run.state;
            WorkflowEngine::transition(&mut run, target_state, workflow, evidence.as_ref())?;
            store.save(&run)?;
            store.write_task_packet(&run)?;

            println!(
                "Advanced task '{}': {:?} -> {:?}",
                id, prev_state, run.state
            );
            Ok(())
        }

        TaskAction::Status { id, path } => {
            let store = TaskStore::new(&path);
            if let Some(task_id) = id {
                let run = store.load(&task_id)?;
                let evidence = store.load_evidence(&task_id)?;
                println!("Task: {} — {}", run.contract.task_id, run.contract.title);
                println!(
                    "Workflow: {}",
                    run.contract
                        .workflow_id
                        .as_deref()
                        .unwrap_or("feature-development")
                );
                println!("State: {:?}", run.state);
                println!("Plan Approved: {}", run.plan_approved);
                println!("History: {}", run.history.join(" -> "));
                println!("Assignments ({}):", run.assignments.len());
                for a in &run.assignments {
                    println!(
                        "  - {} -> {} (read_only={}, branch={})",
                        a.role,
                        a.provider,
                        a.read_only,
                        a.branch.as_deref().unwrap_or("-")
                    );
                }
                match evidence {
                    Some(ev) => println!(
                        "Evidence: tests_passed={}, review_verdict={:?}, checks={}",
                        ev.tests_passed,
                        ev.review_verdict,
                        ev.checks.len()
                    ),
                    None => println!("Evidence: none recorded yet (run `ptechstack verify`)"),
                }
            } else {
                let runs = store.list()?;
                if runs.is_empty() {
                    println!("No tasks found in .ptechstack/runs/. Create one with `ptechstack task create`.");
                } else {
                    for run in runs {
                        println!(
                            "- {} [{:?}] {} (approved={}, agents={})",
                            run.contract.task_id,
                            run.state,
                            run.contract.title,
                            run.plan_approved,
                            run.assignments.len()
                        );
                    }
                }
            }
            Ok(())
        }

        TaskAction::Packet { id, path } => {
            let store = TaskStore::new(&path);
            let run = store.load(&id)?;
            let packet = store.write_task_packet(&run)?;
            println!("Wrote task packet to {}", packet.display());
            Ok(())
        }
    }
}

fn cmd_worktree(action: WorktreeAction) -> Result<()> {
    match action {
        WorktreeAction::Create {
            task,
            role,
            base,
            path,
        } => {
            let info = WorktreeManager::create(&path, &task, &role, base.as_deref())
                .map_err(|e| anyhow!(e))?;
            println!(
                "Created isolated worktree for '{}' ({}):\n  Branch: {}\n  Path: {}",
                info.task_id,
                info.role,
                info.branch,
                info.path.display()
            );
            Ok(())
        }
        WorktreeAction::List { path } => {
            let out = WorktreeManager::list(&path).map_err(|e| anyhow!(e))?;
            print!("{out}");
            Ok(())
        }
        WorktreeAction::Remove {
            task,
            role,
            force,
            path,
        } => {
            WorktreeManager::remove(&path, &task, &role, force).map_err(|e| anyhow!(e))?;
            println!("Removed worktree for '{}' ({}).", task, role);
            Ok(())
        }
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

    let config_path = root.join("ptechstack.yaml");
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
        "Ptechstack initialized! Next: run `ptechstack install github:<owner>/<pack>` or `ptechstack sync`."
    );
    Ok(())
}

fn cmd_install_recursive(
    root: &Path,
    source: &str,
    subdir: Option<String>,
    force: bool,
    no_deps: bool,
    visited: &mut HashSet<String>,
) -> Result<()> {
    // Resolve pack alias/id from built-in shortcuts OR open marketplace/index.json
    let market_index = load_marketplace_index(root);
    let market_match = market_index.packs.iter().find(|p| {
        p.id.eq_ignore_ascii_case(source.trim())
            || p.alias
                .as_deref()
                .is_some_and(|a| a.eq_ignore_ascii_case(source.trim()))
    });

    let (resolved_source, subdir) = if let Some(mp) = market_match {
        if let Some(dep_notice) = &mp.deprecated {
            eprintln!(
                "[WARN] Pack '{}' is deprecated: {}{}",
                mp.id,
                dep_notice.reason,
                dep_notice
                    .replacement
                    .as_deref()
                    .map(|r| format!(" (use '{r}' instead)"))
                    .unwrap_or_default()
            );
        }
        (mp.source.clone(), subdir.or_else(|| mp.subdir.clone()))
    } else {
        resolve_pack_alias(source, subdir)
    };

    let mut config = load_or_default_config(root)?;
    let parsed = parse_pack_source(&resolved_source)?;
    let kind = parsed.kind;
    let pack_name = parsed.name;
    let location = parsed.location;
    let git_url = parsed.git_url;
    let git_ref = parsed.git_ref;

    if !visited.insert(pack_name.clone()) {
        return Ok(());
    }

    let packs_dir = root.join(".ptechstack").join("packs");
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
            let git_meta = dest.join(".git");
            if git_meta.exists() {
                let _ = fs::remove_dir_all(&git_meta);
            }
        }
    }

    // Security & SemVer compatibility audit gate before registration
    let load_root = match &subdir {
        Some(sub) => dest.join(sub),
        None => dest.clone(),
    };
    let audit_report = audit_pack_dir(&load_root, env!("CARGO_PKG_VERSION"))?;
    if !audit_report.passed && !force {
        let _ = fs::remove_dir_all(&dest);
        for f in &audit_report.findings {
            if matches!(f.severity, AuditSeverity::Critical | AuditSeverity::High) {
                eprintln!("[{:?}] {} ({}) — {}", f.severity, f.code, f.path, f.message);
            }
        }
        bail!(
            "Rejected pack '{}' due to failed security/compatibility audit (risk={}, score={}/100). Re-run with --force only if you trust the source.",
            pack_name,
            audit_report.risk_level,
            audit_report.score
        );
    }

    // Schema validation gate before registering pack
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

    // Resolve and install declared dependencies (from ptechstack-pack.yaml or marketplace/index.json)
    if !no_deps {
        let mut deps: Vec<String> = audit_report
            .manifest
            .as_ref()
            .map(|m| m.dependencies.clone())
            .unwrap_or_default();
        if let Some(mp) = market_match {
            for d in &mp.dependencies {
                if !deps.contains(d) {
                    deps.push(d.clone());
                }
            }
        }
        for dep in deps {
            let already_installed = config
                .installed_packs
                .iter()
                .any(|p| p.name.eq_ignore_ascii_case(&dep));
            if !already_installed && !visited.contains(&dep) {
                println!("Resolving dependency '{dep}' for pack '{pack_name}'...");
                cmd_install_recursive(root, &dep, None, force, no_deps, visited)?;
                // Reload config after dependency updated ptechstack.yaml
                config = load_or_default_config(root)?;
            }
        }
    }

    config.installed_packs.retain(|p| p.name != pack_name);
    config.installed_packs.push(RegistrySource {
        name: pack_name.clone(),
        kind,
        location,
        subdir,
    });

    let config_path = root.join("ptechstack.yaml");
    fs::write(&config_path, serde_yaml::to_string(&config)?)?;

    println!(
        "Installed pack '{}' (audit={}/100 [{}], {} skills, {} workflows, {} policies). Run `ptechstack sync` to compile to AI adapters.",
        pack_name,
        audit_report.score,
        audit_report.risk_level,
        pack_registry.skills.len(),
        pack_registry.workflows.len(),
        pack_registry.policies.len()
    );
    Ok(())
}

fn cmd_sync(root: &Path, target_override: Vec<TargetArg>, options: &SyncOptions) -> Result<()> {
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

    let mode_label = if options.compact {
        "compact/progressive"
    } else {
        "full"
    };
    for target in targets {
        let adapter = adapter_for(target);
        let report = adapter.sync_with_options(root, &config, &registry, options)?;
        println!(
            "Synced {} ({}, mode={}) -> {} file(s)",
            report.target,
            report.category,
            mode_label,
            report.files_written.len()
        );
    }

    // Automatically sync any declarative external custom adapters (.ptechstack/adapters/*.yaml or installed packs)
    let custom_adapters = discover_custom_adapters(root);
    for custom in custom_adapters {
        let report = custom.sync_with_options(root, &config, &registry, options)?;
        println!(
            "Synced {} ({}, mode={}) -> {} file(s)",
            report.target,
            report.category,
            mode_label,
            report.files_written.len()
        );
    }

    Ok(())
}

fn cmd_budget(root: &Path, max_always_on: usize, as_json: bool) -> Result<()> {
    let report = BudgetAnalyzer::analyze(root, max_always_on);
    if as_json {
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }

    println!("Ptechstack — Token Budget Report");
    println!("======================================");
    println!("Always-on threshold: {} tokens/turn", report.max_always_on_tokens);

    if report.always_on_files.is_empty() {
        println!("Always-on rule files: none found (run `ptechstack sync` first)");
    } else {
        println!("\nAlways-on rule files (loaded every turn):");
        for f in &report.always_on_files {
            println!(
                "  - {:<14} ~{:>5} tokens ({} bytes)",
                f.path.display(),
                f.estimated_tokens,
                f.bytes
            );
        }
    }

    println!(
        "\nLazy-loaded skill assets: {} file(s), ~{} total tokens (loaded ONLY on demand)",
        report.lazy_skill_files.len(),
        report.total_lazy_skill_tokens
    );
    println!(
        "Monolithic baseline (if all skills were always-on): ~{} tokens/turn",
        report.monolithic_baseline_tokens
    );
    println!(
        "Ptechstack always-on average:                 ~{} tokens/turn",
        report.average_always_on_tokens
    );
    println!(
        "Estimated per-turn input token savings:             {:.1}%",
        report.estimated_savings_percent
    );

    if !report.warnings.is_empty() {
        println!("\nWarnings:");
        for w in &report.warnings {
            println!("  [WARN] {w}");
        }
    }
    Ok(())
}

fn cmd_context_pack(root: &Path, task_id: &str, max_tokens: usize) -> Result<()> {
    let store = TaskStore::new(root);
    let run = store.load(task_id)?;
    let pack = ContextPacker::build(root, &run, max_tokens)?;
    println!(
        "Built compact context pack: {}\n  Estimated tokens: ~{} / {} (truncated={})",
        pack.path.display(),
        pack.estimated_tokens,
        max_tokens,
        pack.truncated
    );
    Ok(())
}

fn cmd_eval(
    root: &Path,
    task_id: Option<&str>,
    min_score: Option<u32>,
    as_json: bool,
) -> Result<()> {
    let start = Instant::now();
    let config = load_or_default_config(root)?;
    let mut registry = load_merged_registry(root, &config)?;
    let root_reg = root.join("registry");
    if registry.skills.is_empty() && root_reg.is_dir() {
        registry.merge(Registry::load_from_dir(&root_reg)?);
    }

    let report = EvaluationEngine::evaluate_workspace(root, &registry, task_id);
    let saved = EvaluationEngine::save_report(root, &report)?;
    let telemetry = TelemetryLogger::new(root);
    let _ = telemetry.record_span(
        "ptechstack.eval",
        "cli",
        "ok",
        start.elapsed().as_millis() as u64,
        json!({ "score": report.total_score, "grade": report.grade }),
    );
    let _ = telemetry.record_audit(
        "cli",
        "developer",
        "evaluate_workspace",
        task_id.unwrap_or("workspace"),
        "recorded",
        format!("Score {}/{} (Grade {})", report.total_score, report.max_score, report.grade),
    );

    if as_json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "Ptechstack Evaluation Benchmark — Grade {} ({}/{})",
            report.grade, report.total_score, report.max_score
        );
        println!("====================================================");
        for dim in &report.dimensions {
            println!(
                "  - {:<24} {:>2}/{:<2}  {}",
                dim.name, dim.score, dim.max_score, dim.summary
            );
        }
        if !report.recommendations.is_empty() {
            println!("\nRecommendations:");
            for rec in &report.recommendations {
                println!("  * {rec}");
            }
        }
        println!("\nSaved evaluation artifact: {}", saved.display());
    }

    if let Some(threshold) = min_score {
        if report.total_score < threshold {
            bail!(
                "Evaluation score {} is below required --min-score {}",
                report.total_score,
                threshold
            );
        }
    }
    Ok(())
}

fn cmd_audit(root: &Path, limit: usize, as_json: bool) -> Result<()> {
    let telemetry = TelemetryLogger::new(root);
    let audits = telemetry.read_recent_audits(limit);
    let traces = telemetry.read_recent_traces(limit);

    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({ "audits": audits, "traces": traces }))?
        );
        return Ok(());
    }

    println!("Ptechstack Governance Audit & OTel Traces");
    println!("=========================================");
    println!("Audit events ({}):", audits.len());
    for a in &audits {
        println!(
            "  [{}] {} ({}) -> {} on '{}' [{}] {}",
            a.timestamp.format("%Y-%m-%d %H:%M:%S"),
            a.actor,
            a.role,
            a.action,
            a.target,
            a.outcome,
            a.details
        );
    }
    println!("\nOTel trace spans ({}):", traces.len());
    for t in &traces {
        let short_trace: String = t.trace_id.chars().take(8).collect();
        println!(
            "  [{}] {} ({}ms, status={}, trace={})",
            t.timestamp.format("%Y-%m-%d %H:%M:%S"),
            t.name,
            t.duration_ms,
            t.status,
            short_trace
        );
    }
    Ok(())
}

fn cmd_rbac(root: &Path, role: WorkspaceRole, action: RbacAction) -> Result<()> {
    let telemetry = TelemetryLogger::new(root);
    match RbacEnforcer::check(role, action) {
        Ok(()) => {
            let _ = telemetry.record_audit(
                "cli",
                format!("{role:?}").to_lowercase(),
                format!("{action:?}"),
                "workspace",
                "allowed",
                "RBAC check passed",
            );
            println!("ALLOWED: role '{role:?}' may perform '{action:?}'.");
            Ok(())
        }
        Err(err) => {
            let _ = telemetry.record_audit(
                "cli",
                format!("{role:?}").to_lowercase(),
                format!("{action:?}"),
                "workspace",
                "denied",
                err.to_string(),
            );
            bail!("{err}");
        }
    }
}

fn cmd_telemetry(root: &Path, limit: usize, out: Option<PathBuf>) -> Result<()> {
    let config = load_or_default_config(root)?;
    let telemetry = TelemetryLogger::new(root);
    let otlp = telemetry.export_otlp_json(&config.project_name, limit);
    let pretty = serde_json::to_string_pretty(&otlp)?;
    if let Some(dest) = out {
        if let Some(parent) = dest.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        fs::write(&dest, &pretty)?;
        println!("Exported OTLP/JSON traces to {}", dest.display());
    } else {
        println!("{pretty}");
    }
    Ok(())
}

fn cmd_doctor(root: &Path, fix: bool, as_json: bool) -> Result<()> {
    let mut actions_taken: Vec<String> = Vec::new();

    if fix {
        let cfg_path = root.join("ptechstack.yaml");
        if !cfg_path.is_file() {
            let seed = root.join("registry");
            let from_reg = if seed.is_dir() { Some(seed) } else { None };
            cmd_init(root, None, from_reg)?;
            actions_taken.push("Initialized ptechstack.yaml workspace config".to_string());
        }

        let adapter_files = [
            "CLAUDE.md",
            "GEMINI.md",
            "AGENTS.md",
            ".ptechstack/chatgpt/PROJECT_INSTRUCTIONS.md",
            ".cursor/rules/ptechstack-core.mdc",
            ".github/copilot-instructions.md",
            ".windsurf/rules/ptechstack-core.md",
        ];
        let missing_any = adapter_files.iter().any(|f| !root.join(f).is_file());
        let budget_pre = BudgetAnalyzer::analyze(root, 800);
        if missing_any || !budget_pre.warnings.is_empty() {
            cmd_sync(root, Vec::new(), &SyncOptions { compact: true })?;
            actions_taken.push(
                "Synced all 7 AI adapters in Progressive Disclosure compact mode".to_string(),
            );
        }
    }

    let cfg_exists = root.join("ptechstack.yaml").is_file();
    let config = load_or_default_config(root)?;
    let mut registry = load_merged_registry(root, &config)?;
    let root_reg = root.join("registry");
    if registry.skills.is_empty() && root_reg.is_dir() {
        registry.merge(Registry::load_from_dir(&root_reg)?);
    }

    let validation = Validator::validate(&registry);
    let budget = BudgetAnalyzer::analyze(root, 800);
    let eval = EvaluationEngine::evaluate_workspace(root, &registry, None);

    let git_ok = Command::new("git")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    let adapter_files = [
        ("Claude Code", "CLAUDE.md"),
        ("Gemini CLI", "GEMINI.md"),
        ("OpenAI Codex", "AGENTS.md"),
        ("ChatGPT Web", ".ptechstack/chatgpt/PROJECT_INSTRUCTIONS.md"),
        ("Cursor", ".cursor/rules/ptechstack-core.mdc"),
        ("GitHub Copilot", ".github/copilot-instructions.md"),
        ("Windsurf", ".windsurf/rules/ptechstack-core.md"),
    ];
    let total_adapters = adapter_files.len();
    let synced_adapters = adapter_files
        .iter()
        .filter(|(_, rel)| root.join(rel).is_file())
        .count();

    let checks = vec![
        json!({
            "name": "workspace_config",
            "status": if cfg_exists { "pass" } else { "warn" },
            "detail": if cfg_exists {
                format!("ptechstack.yaml present (project='{}')", config.project_name)
            } else {
                "ptechstack.yaml missing — run `ptechstack init` or `ptechstack doctor --fix`".to_string()
            }
        }),
        json!({
            "name": "registry_health",
            "status": if !validation.has_errors() && !registry.skills.is_empty() { "pass" } else if validation.has_errors() { "fail" } else { "warn" },
            "detail": format!(
                "{} skills, {} workflows, {} policies ({} errors, {} warnings)",
                registry.skills.len(),
                registry.workflows.len(),
                registry.policies.len(),
                validation.error_count(),
                validation.warning_count()
            )
        }),
        json!({
            "name": "cross_ai_adapters",
            "status": if synced_adapters == total_adapters { "pass" } else { "warn" },
            "detail": format!("{synced_adapters}/{total_adapters} AI adapters synced (Claude, Gemini, Codex, ChatGPT, Cursor, Copilot, Windsurf)")
        }),
        json!({
            "name": "token_budget",
            "status": if !budget.always_on_files.is_empty() && budget.warnings.is_empty() { "pass" } else { "warn" },
            "detail": format!(
                "Always-on avg ~{} tokens/turn ({:.1}% saved vs monolithic baseline)",
                budget.average_always_on_tokens, budget.estimated_savings_percent
            )
        }),
        json!({
            "name": "git_cli",
            "status": if git_ok { "pass" } else { "warn" },
            "detail": if git_ok {
                "git CLI available for community packs & isolated worktrees"
            } else {
                "git CLI not found on PATH (required for `ptechstack install github:...` and worktrees)"
            }
        }),
    ];

    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "grade": eval.grade,
                "score": eval.total_score,
                "max_score": eval.max_score,
                "actions_taken": actions_taken,
                "checks": checks,
                "recommendations": eval.recommendations
            }))?
        );
        return Ok(());
    }

    println!(
        "Ptechstack Doctor — Grade {} ({}/{})",
        eval.grade, eval.total_score, eval.max_score
    );
    println!("=========================================");
    for item in &checks {
        let status = item["status"].as_str().unwrap_or("warn").to_uppercase();
        let name = item["name"].as_str().unwrap_or("");
        let detail = item["detail"].as_str().unwrap_or("");
        println!("  [{status:<4}] {name:<18} {detail}");
    }
    if !actions_taken.is_empty() {
        println!("\nAuto-fix actions applied:");
        for act in &actions_taken {
            println!("  + {act}");
        }
    }
    if !eval.recommendations.is_empty() {
        println!("\nHow to reach Grade A (100/100):");
        for rec in &eval.recommendations {
            println!("  * {rec}");
        }
        if !fix {
            println!("  * Tip: run `ptechstack doctor --fix` to apply safe defaults automatically.");
        }
    } else {
        println!("\nWorkspace is healthy and optimized for all 7+ AI assistants!");
    }
    Ok(())
}

fn cmd_keygen(key_id: Option<String>, out_dir: Option<PathBuf>, as_json: bool) -> Result<()> {
    let kp = generate_ed25519_keypair(key_id.as_deref())?;
    if let Some(dir) = &out_dir {
        fs::create_dir_all(dir)?;
        fs::write(dir.join("publisher.pub"), format!("{}\n", kp.public_key_hex))?;
        fs::write(dir.join("publisher.key"), format!("{}\n", kp.private_key_hex))?;
    }
    if as_json {
        println!("{}", serde_json::to_string_pretty(&kp)?);
    } else {
        println!("Generated Ed25519 Publisher Keypair:");
        println!("  Key ID:      {}", kp.key_id);
        println!("  Public Key:  {}  (safe to publish in marketplace/index.json)", kp.public_key_hex);
        println!("  Private Key: {}  (KEEP SECRET — store in CI secrets / password manager)", kp.private_key_hex);
        if let Some(dir) = out_dir {
            println!("  Saved files: {}/publisher.pub & {}/publisher.key", dir.display(), dir.display());
        }
    }
    Ok(())
}

fn cmd_sign_pack(
    pack_dir: &Path,
    private_key: Option<String>,
    key: Option<String>,
    key_id: Option<String>,
) -> Result<()> {
    let resolved_ed25519 = private_key.or_else(|| {
        std::env::var("PTECHSTACK_ED25519_PRIVATE_KEY")
            .ok()
            .filter(|v| !v.trim().is_empty())
    });
    let sig = if let Some(ed_priv) = resolved_ed25519 {
        sign_pack_dir_ed25519(pack_dir, &ed_priv, key_id.as_deref())?
    } else {
        let resolved_key = key.or_else(|| {
            std::env::var("PTECHSTACK_SIGNING_KEY")
                .ok()
                .filter(|v| !v.trim().is_empty())
        });
        sign_pack_dir(pack_dir, resolved_key.as_deref(), key_id.as_deref())?
    };
    let out = write_pack_signature(pack_dir, &sig)?;
    println!(
        "Signed pack at {}\n  Algorithm: {}\n  Key ID: {}\n  Files hashed: {}\n  Merkle Root SHA-256: {}\n  Signature file: {}",
        pack_dir.display(),
        sig.algorithm,
        sig.key_id,
        sig.files.len(),
        sig.root_sha256,
        out.display()
    );
    if let Some(pk) = &sig.public_key {
        println!("  Ed25519 Public Key: {pk}");
    }
    Ok(())
}

fn cmd_verify_pack(
    pack_dir: &Path,
    public_key: Option<String>,
    key: Option<String>,
    require_key: bool,
    as_json: bool,
) -> Result<()> {
    let resolved_pub = public_key.or_else(|| {
        std::env::var("PTECHSTACK_ED25519_PUBLIC_KEY")
            .ok()
            .filter(|v| !v.trim().is_empty())
    });
    let resolved_key = key.or_else(|| {
        std::env::var("PTECHSTACK_SIGNING_KEY")
            .ok()
            .filter(|v| !v.trim().is_empty())
    });
    let report = verify_pack_dir_with_keys(
        pack_dir,
        resolved_key.as_deref(),
        resolved_pub.as_deref(),
        require_key,
    )?;
    if as_json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else if report.valid {
        println!(
            "VERIFIED: pack '{}' passed integrity check ({} files, algorithm={}, key_id={}, signature_checked={})",
            pack_dir.display(),
            report.verified_files,
            report.algorithm,
            report.key_id,
            report.signature_checked
        );
    } else {
        println!("FAILED pack verification for '{}':", pack_dir.display());
        for err in &report.errors {
            println!("  [ERROR] {err}");
        }
    }
    if !report.valid {
        bail!(
            "Pack verification failed with {} error(s).",
            report.errors.len()
        );
    }
    Ok(())
}

fn cmd_import(
    root: &Path,
    file: &Path,
    dry_run: bool,
    no_sync: bool,
    as_json: bool,
) -> Result<()> {
    let src_path = if file.is_absolute() || file.is_file() {
        file.to_path_buf()
    } else {
        root.join(file)
    };
    if !src_path.is_file() {
        bail!(
            "Rule file '{}' not found. Pass a valid file such as `ptechstack import ./CLAUDE.md`.",
            src_path.display()
        );
    }

    let raw = fs::read_to_string(&src_path)
        .with_context(|| format!("Failed to read {}", src_path.display()))?;
    let plan = plan_monolithic_import(&src_path, &raw);
    if plan.skills.is_empty() {
        bail!(
            "No importable content found in '{}'.",
            src_path.display()
        );
    }

    let mut backup_path: Option<PathBuf> = None;
    let mut written_count = 0usize;

    let after_tokens = if dry_run {
        // Estimate compact Progressive Disclosure root index tokens (preamble invariants + ~22 tokens/skill row)
        let inv_tokens: usize = plan
            .invariants
            .iter()
            .map(|r| r.len().div_ceil(4) + 2)
            .sum();
        180 + inv_tokens + plan.skills.len() * 22
    } else {
        // 1. Save safety backup of the original monolithic file
        let backup_dir = root.join(".ptechstack").join("backups");
        fs::create_dir_all(&backup_dir)?;
        let fname = src_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("rules.md");
        let bak = backup_dir.join(format!("{fname}.bak"));
        fs::write(&bak, &raw)?;
        backup_path = Some(bak);

        // 2. Ensure ptechstack.yaml exists and preserve extracted top-level invariants
        let mut config = load_or_default_config(root)?;
        if config.project_name == "my-project" {
            if let Some(dir_name) = root
                .canonicalize()
                .ok()
                .and_then(|p| p.file_name().map(|s| s.to_string_lossy().to_string()))
            {
                config.project_name = dir_name;
            }
        }
        for inv in &plan.invariants {
            if !config.project_rules.iter().any(|existing| existing == inv) {
                config.project_rules.push(inv.clone());
            }
        }
        let cfg_path = root.join("ptechstack.yaml");
        fs::write(&cfg_path, serde_yaml::to_string(&config)?)?;

        // 3. Write extracted lazy-loaded SKILL.md files into project registry
        let reg_dir = root.join(&config.registry_dir);
        let written = write_imported_skills(&reg_dir, &plan.skills)?;
        written_count = written.len();

        // 4. Compile compact Progressive Disclosure root indexes across all 4 AI adapters
        if !no_sync {
            let merged = load_merged_registry(root, &config)?;
            let opts = SyncOptions { compact: true };
            for target in &config.adapters {
                let adapter = adapter_for(*target);
                let _ = adapter.sync_with_options(root, &config, &merged, &opts)?;
            }
            let budget = BudgetAnalyzer::analyze(root, 800);
            budget.average_always_on_tokens
        } else {
            let inv_tokens: usize = plan
                .invariants
                .iter()
                .map(|r| r.len().div_ceil(4) + 2)
                .sum();
            180 + inv_tokens + plan.skills.len() * 22
        }
    };

    let savings_percent = if plan.before_tokens > after_tokens && plan.before_tokens > 0 {
        ((plan.before_tokens - after_tokens) as f64 / plan.before_tokens as f64) * 100.0
    } else {
        0.0
    };

    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "source_file": src_path,
                "dry_run": dry_run,
                "synced": !dry_run && !no_sync,
                "backup_path": backup_path,
                "before_tokens": plan.before_tokens,
                "after_tokens": after_tokens,
                "savings_percent": (savings_percent * 10.0).round() / 10.0,
                "invariants_preserved": plan.invariants.len(),
                "skills_extracted": plan.skills.len(),
                "skills_written": written_count,
                "skills": plan.skills.iter().map(|s| json!({
                    "name": s.name,
                    "title": s.title,
                    "category": s.category,
                    "read_only": s.read_only,
                    "estimated_tokens": s.estimated_tokens
                })).collect::<Vec<_>>()
            }))?
        );
        return Ok(());
    }

    println!("Ptechstack Import — Monolithic Rules -> Progressive Disclosure");
    println!("================================================================");
    println!("Source file:    {}", src_path.display());
    if dry_run {
        println!("Mode:           DRY RUN (no files modified)");
    } else if let Some(bak) = &backup_path {
        println!("Backup saved:   {}", bak.display());
    }
    println!(
        "Extracted:      {} lazy-loaded skill(s), {} root invariant(s)",
        plan.skills.len(),
        plan.invariants.len()
    );
    for s in &plan.skills {
        let mode = if s.read_only { "RO" } else { "RW" };
        println!(
            "  - {:<36} (~{:>4} tokens, {}, {})",
            s.name, s.estimated_tokens, mode, s.category
        );
    }
    println!();
    println!(
        "Before (monolithic always-on):  ~{:>5} tokens/turn",
        plan.before_tokens
    );
    println!(
        "After  (compact root index):    ~{:>5} tokens/turn",
        after_tokens
    );
    println!(
        "Estimated per-turn savings:      {:>5.1}%",
        savings_percent
    );
    if !dry_run && !no_sync {
        println!("\nSynced compact Progressive Disclosure indexes to all 7 AI adapters (Claude, Gemini, Codex, ChatGPT, Cursor, Copilot, Windsurf)!");
    } else if dry_run {
        println!(
            "\nRe-run without `--dry-run` to extract skills and optimize all 7 AI adapters automatically."
        );
    }
    Ok(())
}

fn cmd_handoff(
    root: &Path,
    task_id: &str,
    from_provider: &str,
    to_provider: &str,
    max_tokens: usize,
    as_json: bool,
) -> Result<()> {
    let store = TaskStore::new(root);
    let run = store.load(task_id)?;
    let evidence = store.load_evidence(task_id).unwrap_or(None);
    let packet = build_handoff_packet(
        root,
        &run,
        evidence.as_ref(),
        from_provider,
        to_provider,
        max_tokens,
    );
    let (json_path, md_path) = save_handoff_packet(root, &packet)?;

    if as_json {
        println!("{}", serde_json::to_string_pretty(&packet)?);
    } else {
        println!("{}", render_handoff_markdown(&packet));
        println!("---");
        println!(
            "Estimated tokens: ~{} / {} | Saved: {} & {}",
            packet.estimated_tokens,
            max_tokens,
            json_path.display(),
            md_path.display()
        );
    }
    Ok(())
}

fn fetch_remote_marketplace_index(root: &Path, url: &str) -> Result<MarketplaceIndex> {
    let trimmed = url.trim();
    let is_local =
        trimmed.starts_with("http://127.0.0.1") || trimmed.starts_with("http://localhost");
    if !trimmed.starts_with("https://") && !is_local {
        bail!("Refusing non-HTTPS remote marketplace URL '{trimmed}'. Use https://.");
    }
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent(format!("ptechstack/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .context("Failed to initialize HTTPS client")?;
    let resp = client
        .get(trimmed)
        .send()
        .with_context(|| format!("Failed to fetch remote marketplace index from {trimmed}"))?;
    if !resp.status().is_success() {
        bail!(
            "Remote marketplace returned HTTP {} for {}",
            resp.status(),
            trimmed
        );
    }
    let index: MarketplaceIndex = resp
        .json()
        .context("Remote marketplace index is not valid MarketplaceIndex JSON")?;

    // Cache fetched index locally under .ptechstack/marketplace-cache.json
    let cache_dir = root.join(".ptechstack");
    let _ = fs::create_dir_all(&cache_dir);
    if let Ok(pretty) = serde_json::to_string_pretty(&index) {
        let _ = fs::write(cache_dir.join("marketplace-cache.json"), pretty);
    }
    Ok(index)
}

fn cmd_marketplace(
    root: &Path,
    query: &str,
    remote: bool,
    registry_url: Option<&str>,
    as_json: bool,
) -> Result<()> {
    let (source_label, index) = if remote {
        let url = registry_url.unwrap_or(DEFAULT_REMOTE_MARKETPLACE_URL);
        let fetched = fetch_remote_marketplace_index(root, url)?;
        (format!("remote:{url}"), fetched)
    } else {
        ("local/embedded".to_string(), load_marketplace_index(root))
    };
    let matches = search_marketplace(&index, query);
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "source": source_label,
                "schema_version": index.schema_version,
                "updated_at": index.updated_at,
                "query": query,
                "count": matches.len(),
                "packs": matches
            }))?
        );
        return Ok(());
    }

    println!(
        "Ptechstack Open Community Marketplace (schema v{}, source={}, {} pack(s))",
        index.schema_version,
        source_label,
        matches.len()
    );
    println!("========================================================================");
    for pack in &matches {
        let badge = if pack.verified { "verified" } else { &pack.tier };
        let alias = pack
            .alias
            .as_deref()
            .map(|a| format!(" (alias: `ptechstack add {a}`)"))
            .unwrap_or_default();
        println!(
            "  - {} v{} [{}] by @{}{}",
            pack.id, pack.version, badge, pack.author, alias
        );
        println!("    {}", pack.description);
        if let Some(compat) = &pack.ptechstack_compat {
            println!("    Compat: {compat} | Deps: {}", if pack.dependencies.is_empty() { "none".to_string() } else { pack.dependencies.join(", ") });
        }
        println!("    Install: ptechstack install {}", pack.source);
    }
    if matches.is_empty() {
        println!("  No packs matched '{query}'. Contribute yours via PR to marketplace/index.json!");
    }
    Ok(())
}

fn cmd_audit_pack(pack_dir: &Path, as_json: bool) -> Result<()> {
    let report = audit_pack_dir(pack_dir, env!("CARGO_PKG_VERSION"))?;
    if as_json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "Ptechstack Community Pack Security Audit — {} (score {}/100, risk={})",
            if report.passed { "PASSED" } else { "FAILED" },
            report.score,
            report.risk_level
        );
        println!("==================================================================");
        println!(
            "  Pack: {} | Files scanned: {} | Compat OK: {} | Signed: {}",
            report.pack_dir, report.files_scanned, report.compat_ok, report.signature_present
        );
        if report.findings.is_empty() {
            println!("  No issues detected.");
        } else {
            for f in &report.findings {
                println!("  [{:?}] {} ({}) — {}", f.severity, f.code, f.path, f.message);
            }
        }
    }
    if !report.passed {
        bail!(
            "Pack audit failed with risk_level='{}' (score {}/100).",
            report.risk_level,
            report.score
        );
    }
    Ok(())
}

fn cmd_adapters(root: &Path, as_json: bool) -> Result<()> {
    let builtin = [
        ("claude-code", "Claude Code", "CLAUDE.md", ".claude/skills/"),
        ("gemini-cli", "Gemini CLI", "GEMINI.md", ".gemini/skills/"),
        ("codex", "OpenAI Codex", "AGENTS.md", ".agents/skills/"),
        (
            "chatgpt-web",
            "ChatGPT Web",
            ".ptechstack/chatgpt/PROJECT_INSTRUCTIONS.md",
            ".ptechstack/chatgpt/SKILL_PACK.md",
        ),
        (
            "cursor",
            "Cursor",
            ".cursor/rules/ptechstack-core.mdc",
            ".cursor/rules/*.mdc",
        ),
        (
            "copilot",
            "GitHub Copilot",
            ".github/copilot-instructions.md",
            ".github/instructions/*.instructions.md",
        ),
        (
            "windsurf",
            "Windsurf",
            ".windsurf/rules/ptechstack-core.md",
            ".windsurf/rules/*.md",
        ),
    ];
    let custom = discover_custom_adapters(root);

    if as_json {
        let builtin_json: Vec<_> = builtin
            .iter()
            .map(|(id, name, root_file, skills_dir)| {
                json!({
                    "id": id,
                    "name": name,
                    "kind": "built-in",
                    "root_index_path": root_file,
                    "skills_dir": skills_dir
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "built_in_count": builtin.len(),
                "custom_count": custom.len(),
                "built_in": builtin_json,
                "custom": custom
            }))?
        );
        return Ok(());
    }

    println!(
        "Ptechstack Adapters ({} built-in + {} custom declarative)",
        builtin.len(),
        custom.len()
    );
    println!("=========================================================");
    for (id, name, root_file, skills_dir) in builtin {
        println!("  [built-in] {:<14} {:<16} {} -> {}", id, name, root_file, skills_dir);
    }
    for c in &custom {
        println!(
            "  [custom]   {:<14} {:<16} {} -> {} (by @{})",
            c.id,
            c.name,
            c.root_index_path,
            c.skills_dir,
            if c.author.is_empty() {
                "local"
            } else {
                &c.author
            }
        );
    }
    if custom.is_empty() {
        println!("\nTip: Add any external AI tool (Cline, Aider, Roo Code...) by placing a YAML manifest in .ptechstack/adapters/<name>.yaml (see examples/custom-adapters/).");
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
    let evidence_dir = root.join(".ptechstack").join("evidence");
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
description: Custom Ptechstack community library pack ({name})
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
    fs::write(pack_dir.join("ptechstack-pack.yaml"), manifest)?;

    let skill_md = r#"---
name: example-skill
version: 0.1.0
description: Starter skill included in your custom Ptechstack library pack.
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
description: Baseline guardrails bundled with this custom Ptechstack pack.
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

A community library pack for **[Ptechstack](https://github.com/TranNhatPhi/ptechstack)** — compatible with Claude Code, Gemini CLI, Codex, and ChatGPT Web.

## Install

```bash
ptechstack install github:<your-org>/{name}
ptechstack sync
```

## Included Contents

- **Skills**: `example-skill`
- **Workflows**: `example-workflow`
- **Policies**: `pack-safety`
"#
    );
    fs::write(pack_dir.join("README.md"), readme)?;

    println!(
        "Created custom Ptechstack library pack at {}.\nPush it to GitHub and anyone can install it via: ptechstack install github:<you>/{}",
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
    let config_path = root.join("ptechstack.yaml");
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
        let pack_root = root.join(".ptechstack").join("packs").join(&pack.name);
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

struct ParsedPackSource {
    kind: RegistrySourceKind,
    name: String,
    location: String,
    git_url: Option<String>,
    git_ref: Option<String>,
}

fn parse_pack_source(source: &str) -> Result<ParsedPackSource> {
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
        return Ok(ParsedPackSource {
            kind: RegistrySourceKind::Github,
            name,
            location: source.to_string(),
            git_url: Some(url),
            git_ref,
        });
    }

    if source.starts_with("https://") || source.starts_with("git@") {
        let name = source
            .rsplit('/')
            .next()
            .unwrap_or("custom-pack")
            .trim_end_matches(".git")
            .to_string();
        return Ok(ParsedPackSource {
            kind: RegistrySourceKind::GitUrl,
            name,
            location: source.to_string(),
            git_url: Some(source.to_string()),
            git_ref: None,
        });
    }

    let path = PathBuf::from(source);
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "local-pack".to_string());
    Ok(ParsedPackSource {
        kind: RegistrySourceKind::Local,
        name,
        location: source.to_string(),
        git_url: None,
        git_ref: None,
    })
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

fn resolve_pack_alias(source: &str, subdir: Option<String>) -> (String, Option<String>) {
    match source.trim().to_lowercase().as_str() {
        "core" | "registry" => (
            "github:TranNhatPhi/ptechstack".to_string(),
            subdir.or_else(|| Some("registry".to_string())),
        ),
        "claude" | "claude-code" => (
            "github:TranNhatPhi/ptechstack-claude-pack".to_string(),
            subdir,
        ),
        "nextjs" | "next" => (
            "github:TranNhatPhi/ptechstack-nextjs-pack".to_string(),
            subdir,
        ),
        "python-ai" | "python" => (
            "github:TranNhatPhi/ptechstack-python-ai-pack".to_string(),
            subdir,
        ),
        "rust" => (
            "github:TranNhatPhi/ptechstack-rust-pack".to_string(),
            subdir,
        ),
        "template" => (
            "github:TranNhatPhi/ptechstack-pack-template".to_string(),
            subdir,
        ),
        _ => (source.to_string(), subdir),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_official_short_pack_aliases() {
        let (src, sub) = resolve_pack_alias("core", None);
        assert_eq!(src, "github:TranNhatPhi/ptechstack");
        assert_eq!(sub.as_deref(), Some("registry"));

        let (src2, sub2) = resolve_pack_alias("claude", None);
        assert_eq!(src2, "github:TranNhatPhi/ptechstack-claude-pack");
        assert!(sub2.is_none());

        let (src3, _) = resolve_pack_alias("nextjs", None);
        assert_eq!(src3, "github:TranNhatPhi/ptechstack-nextjs-pack");

        let (src4, _) = resolve_pack_alias("python-ai", None);
        assert_eq!(src4, "github:TranNhatPhi/ptechstack-python-ai-pack");

        let (src5, _) = resolve_pack_alias("rust", None);
        assert_eq!(src5, "github:TranNhatPhi/ptechstack-rust-pack");

        let (raw, _) = resolve_pack_alias("github:someone/custom-pack", None);
        assert_eq!(raw, "github:someone/custom-pack");
    }
}
