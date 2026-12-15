//! `BuilderFreshSync`: the engine's builder lent to a tool as its `FreshSync` handle.

use super::ProjectBuilder;
use std::sync::Arc;

/// A `FreshSync` that asks the engine's `ProjectBuilder` to hold and sync a root in one index folder. It holds its
/// own reference to the builder, so a sync it starts on another thread can outlive the tool call that asked for it.
pub struct BuilderFreshSync {
    pub(super) builder: Arc<dyn ProjectBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync>>,
    /// The folder key every builder call is asked in (`ProjectBuilder`'s `_in` forms): None is the server's own
    /// folder, a name another folder (spec rule 39).
    pub(super) folder: Option<String>,
}
