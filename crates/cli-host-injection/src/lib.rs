//! Plan and render the context injected by the prompt hook.

mod context_nudge;
mod front_load;
mod other_projects;
mod run_prompt_hook;
mod segment_context;
mod structural_context;

pub use run_prompt_hook::run_prompt_hook;
