//! The tool of Xiu's B2 `reachable` (server spec rules 57 and 60): its definition, its answer read in one
//! state of the index over `orphans::reach`, and the tool that serves it.

mod answer_reachable;
mod handle_reachable;
mod reachable_definition;
mod reachable_json;
mod reachable_tool;
mod reachable_tool_call;
mod read_reachable;
pub use answer_reachable::answer_reachable;
pub use handle_reachable::handle_reachable;
pub use reachable_definition::reachable_definition;
pub use reachable_tool::ReachableTool;

pub mod reach;
