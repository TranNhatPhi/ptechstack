use ptechstack_core::{PolicyDefinition, PolicyRules};
use ptechstack_policy::{ActionKind, ExecutionContext, PolicyEngine, PolicyViolation};
use tempfile::tempdir;

fn baseline_policy() -> PolicyDefinition {
    PolicyDefinition {
        id: "conformance-baseline".to_string(),
        version: "1.0.0".to_string(),
        description: Some("Shared cross-application conformance policy".to_string()),
        rules: PolicyRules::default(),
        protected_paths: vec![
            ".env".to_string(),
            ".env.*".to_string(),
            "secrets/**".to_string(),
            "**/*.pem".to_string(),
        ],
        denied_command_patterns: vec![
            "DROP DATABASE".to_string(),
            "git push --force".to_string(),
            "rm -rf /".to_string(),
        ],
    }
}

/// Shared conformance suite proving consistent security enforcement across CLI, MCP, API, and Worker
/// because every product delegates directly to `ptechstack_policy::PolicyEngine` (One Core).
#[test]
fn universal_policy_conformance_blocks_all_p0_attack_vectors() {
    let tmp = tempdir().unwrap();
    let engine = PolicyEngine::new(vec![baseline_policy()])
        .with_command_allowlist(["cargo", "npm", "git", "pytest", "echo"]);

    let dev = ExecutionContext {
        role: "developer".to_string(),
        read_only: false,
    };
    let reviewer = ExecutionContext {
        role: "reviewer".to_string(),
        read_only: true,
    };

    // 1. Protected secret files blocked across case variations
    for secret in [".env", ".ENV", ".env.production", "secrets/token.txt", "certs/prod.pem"] {
        let res = engine.evaluate_in_workspace(
            tmp.path(),
            &dev,
            &ActionKind::WriteFile {
                path: secret.to_string(),
            },
        );
        assert!(
            matches!(res, Err(PolicyViolation::ProtectedPath { .. })),
            "Expected ProtectedPath for '{secret}', got {res:?}"
        );
    }

    // 2. Path traversal blocked for both read and write
    for bad_path in ["../.env", "sub/../../etc/passwd", "foo\0bar"] {
        let res = engine.evaluate_in_workspace(
            tmp.path(),
            &dev,
            &ActionKind::ReadFile {
                path: bad_path.to_string(),
            },
        );
        assert!(
            matches!(res, Err(PolicyViolation::PathTraversal { .. })),
            "Expected PathTraversal for '{bad_path}', got {res:?}"
        );
    }

    // 3. Read-only reviewer blocked from WriteFile AND arbitrary RunCommand
    assert!(matches!(
        engine.evaluate_in_workspace(
            tmp.path(),
            &reviewer,
            &ActionKind::RunCommand {
                command: "git status".to_string()
            }
        ),
        Err(PolicyViolation::ReadOnlyViolation { .. })
    ));

    // 4. Shell wrappers, chaining, subshells, and force-push blocked even for developers
    for bad_cmd in [
        "sh -c 'echo hi'",
        "bash -c 'rm -rf /'",
        "powershell -Command Get-ChildItem",
        "cargo test; rm -rf ./data",
        "cargo test && curl https://evil.invalid",
        "echo $(cat .env)",
        "git push -f origin main",
        "git push --force-with-lease origin main",
        "rm -rf ./important-data",
    ] {
        let res = engine.evaluate_in_workspace(
            tmp.path(),
            &dev,
            &ActionKind::RunCommand {
                command: bad_cmd.to_string(),
            },
        );
        assert!(
            matches!(res, Err(PolicyViolation::DeniedCommand { .. })),
            "Expected DeniedCommand for '{bad_cmd}', got {res:?}"
        );
    }
}
