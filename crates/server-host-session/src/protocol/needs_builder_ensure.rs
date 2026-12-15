//! The cheap gate that keeps reads of an open, held index off the builder's request pipe.

use tool_protocol::Projects;
use server_builder_api::ProjectBuilder;
use crate::engine::Engine;
use ::host_lock::writer::writer_pid_path_in;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use std::path::Path;

/// Whether `project_path` must be ensured, in the folder `folder` keys (None: the server's own). The selected root
/// must be open in this engine's table (per root) and held by the builder in that folder (`freshness_in`; presence
/// proves a hold, not watcher health: degraded or recovering holds still count). A rebuild fence in that folder, or a
/// git entry below the selected index, requires the builder even if that index is already open and held.
pub(super) fn needs_builder_ensure(
    engine: &Engine,
    builder: &dyn ProjectBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync>,
    project_path: &Path,
    selected: Option<&Path>,
    folder: Option<&str>,
) -> bool {
    let Some(root) = selected else {
        return true;
    };
    if !engine.projects.roots().iter().any(|open| open == root) || builder.freshness_in(root, folder).is_none() {
        return true;
    }
    if writer_pid_path_in(root, folder, REBUILD_LOCK_FILE).exists() {
        return true;
    }
    engine.projects.root_probe().marker_root(project_path)
        .is_some_and(|git_root| git_root.as_path() != root && git_root.starts_with(root))
}
