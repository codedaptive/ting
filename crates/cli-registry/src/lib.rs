//! Register command handlers and MCP tools.

pub mod tool_registry;

pub use tool_registry::tool_registry;

/// A first build has its own answer. Only a rebuild of a finished index needs a warning.
pub fn rebuilding(root: &std::path::Path, folder: Option<&str>) -> bool {
    use host_lock_rebuild::{rebuild_in_progress_in, RebuildInProgress};
    rebuild_in_progress_in(root, folder) == Some(RebuildInProgress::OverFinishedIndex)
}
