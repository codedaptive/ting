//! `BuilderFreshSync::new`.

use super::{BuilderFreshSync, ProjectBuilder};
use std::sync::Arc;

impl BuilderFreshSync {
    /// A fresh-sync handle that holds and syncs through `builder` in the server's own folder.
    pub fn new(builder: Arc<dyn ProjectBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync>>) -> BuilderFreshSync {
        BuilderFreshSync { builder, folder: None }
    }
}
