pub mod chatgpt;
pub mod claude_code;
pub mod codex;
pub mod gemini_cli;
pub mod traits;

pub use chatgpt::ChatGptAdapter;
pub use claude_code::ClaudeCodeAdapter;
pub use codex::CodexAdapter;
pub use gemini_cli::GeminiCliAdapter;
pub use traits::{AdapterCategory, AdapterError, PtechstackAdapter, SyncOptions, SyncReport};

use ptechstack_core::AdapterTarget;

pub fn adapter_for(target: AdapterTarget) -> Box<dyn PtechstackAdapter> {
    match target {
        AdapterTarget::ClaudeCode => Box::new(ClaudeCodeAdapter),
        AdapterTarget::GeminiCli => Box::new(GeminiCliAdapter),
        AdapterTarget::Codex => Box::new(CodexAdapter),
        AdapterTarget::ChatgptWeb => Box::new(ChatGptAdapter),
    }
}
