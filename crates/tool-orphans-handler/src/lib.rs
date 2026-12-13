//! `orphans`: its definition, its call's inputs, its answer read from one state of the index and rendered,
//! and the tool that serves it.

mod handle_orphans;

mod orphans_definition;
mod orphans_text;
mod orphans_tool;
mod orphans_tool_call;
mod read_orphans_args;
mod render_orphans_answer;
pub use handle_orphans::handle_orphans;
pub use tool_orphans_run::OrphansArgs;
pub use orphans_definition::orphans_definition;
pub use orphans_text::orphans_text;
pub use orphans_tool::OrphansTool;
pub use read_orphans_args::read_orphans_args;
