//! Build an explore answer and its record of delivered source.

mod build_explore;
mod build_explore_with_capabilities;
mod explore_allocation_candidates;
pub mod explore_definition;
mod explore_file_limits;
mod explore_focus_note;
mod explore_parts;
mod explore_parts_answer;
mod explore_parts_read;
mod explore_parts_settled;
pub mod handle_explore;
mod handle_explore_with_capabilities;
mod observe_explore_selection;
mod resolve_explore_file_limits;
mod start_explore_diagnostics;

pub use build_explore::build_explore;
use explore_allocation_candidates::explore_allocation_candidates;
pub use explore_definition::explore_definition;
use explore_focus_note::explore_focus_note;
pub use explore_parts::explore_parts;
pub use handle_explore::handle_explore;
pub use handle_explore_with_capabilities::handle_explore_with_capabilities;
use observe_explore_selection::observe_explore_selection;
