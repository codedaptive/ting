//! `BuilderFreshSync::new_in`.

use super::{BuilderFreshSync, ProjectBuilder};
use std::sync::Arc;

impl BuilderFreshSync {
    /// A fresh-sync handle that holds and syncs through `builder` in the folder `folder` keys (None: the server's
    /// own; a name: another folder, as `server_core_projects::projects::folder_key` gives it).
    pub fn new_in(builder: Arc<dyn ProjectBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync>>, folder: Option<String>) -> BuilderFreshSync {
        BuilderFreshSync { builder, folder }
    }
}
