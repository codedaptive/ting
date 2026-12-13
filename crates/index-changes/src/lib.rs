//! Classify file changes and decide which tracked rows need repair.

mod classify_path;
mod heal_zero_node_rows;
mod never_parsed;
mod reconcile;
mod refresh_stats;
mod scope_verdict;
mod scope_verdict_of;
mod sync_plan;

pub use heal_zero_node_rows::heal_zero_node_rows;
pub use never_parsed::never_parsed;
pub use reconcile::reconcile;
pub use refresh_stats::refresh_stats;
pub use scope_verdict::ScopeVerdict;
