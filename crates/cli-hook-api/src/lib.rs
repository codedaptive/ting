//! Workspace discovery and open-index operations for the prompt hook.

mod frontload_probes;
mod hook_answer;
mod hook_engine;
mod hook_index;

pub use frontload_probes::FrontloadProbes;
pub use hook_answer::HookAnswer;
pub use hook_engine::HookEngine;
pub use hook_index::HookIndex;

#[cfg(feature = "contracts")]
pub mod contracts;
