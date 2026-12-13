//! Plan and render the context injected by the prompt hook.

mod context_nudge;
mod front_load;
mod hook_answer;
mod hook_engine;
mod hook_index;
mod other_projects;
mod run_prompt_hook;
mod segment_context;
mod structural_context;

pub use hook_answer::HookAnswer;
pub use hook_engine::HookEngine;
pub use hook_index::HookIndex;
pub use run_prompt_hook::run_prompt_hook;
