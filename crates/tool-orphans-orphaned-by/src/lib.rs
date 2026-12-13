//! The tool of Xiu's B3 `orphaned_by` (server spec rules 57 and 61): its definition, its arguments, its
//! answer read in one state of the index over `orphans::orphaned_by`'s rules, and the tool that serves it.

mod answer_orphaned_by;
mod handle_orphaned_by;
mod orphaned_by_definition;
mod orphaned_by_read;
mod orphaned_by_tool;
mod orphaned_by_tool_call;
mod read_orphaned_by_args;
mod set_candidates;
pub use answer_orphaned_by::answer_orphaned_by;
pub use handle_orphaned_by::handle_orphaned_by;
pub use orphaned_by_definition::orphaned_by_definition;
pub use orphaned_by_tool::OrphanedByTool;

pub mod orphaned_by;
