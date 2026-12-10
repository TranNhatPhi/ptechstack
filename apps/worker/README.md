# Ptechstack Remote Cloud Worker (`apps/worker`)

Pure-Rust remote job execution runner (`ptechstack-worker`) that connects to `ptechstack-api`, enforces hard **PolicyEngine** command guardrails before spawning any shell process, executes verification checks, and submits verifiable `EvidenceReport` JSON + OpenTelemetry spans back to the control plane.

## Quick Start

```bash
# Installed automatically alongside `ptechstack` & `ptechstack-api` via install.ps1 / install.sh (v0.9+)
PTECHSTACK_API_URL="http://127.0.0.1:8080" \
PTECHSTACK_WORKER_ID="worker-ci-01" \
ptechstack-worker

# Run a single poll cycle (great for cron/CI runners)
ptechstack-worker --once
```

## Security Model
- Every claimed job command is evaluated by `ptechstack-policy::PolicyEngine` against both built-in baseline rules (`DROP DATABASE`, `git push --force`, `rm -rf /`) and workspace safety policies (`policies/*.yaml`).
- Violations are rejected with exit code `126` (`status: "rejected"`) **before** any subprocess is created.
