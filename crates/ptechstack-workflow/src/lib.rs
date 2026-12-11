pub mod budget;
pub mod coordinator;
pub mod engine;
pub mod handoff;
pub mod store;
pub mod telemetry;
pub mod verifier;
pub mod worktree;

pub use budget::{BudgetAnalyzer, CompactContextPack, ContextPacker};
pub use coordinator::{Coordinator, CoordinatorError, RoleRouting};
pub use engine::{WorkflowEngine, WorkflowError};
pub use handoff::{
    build_handoff_packet, detect_git_branch, detect_git_head_sha, render_handoff_markdown,
    save_handoff_packet, HandoffPacket,
};
pub use store::{StoreError, TaskStore};
pub use telemetry::{AuditEntry, TelemetryLogger, TraceSpan};
pub use verifier::EvidenceVerifier;
pub use worktree::{WorktreeInfo, WorktreeManager};
