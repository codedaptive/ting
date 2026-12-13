//! What the server asks of the index builder.

use super::ProjectEnsureOutcome;
use ::builder::registry::RegisteredProject;
use index_data::ProjectKind;
use ::builder::{BuilderFreshness, CatchUpOutcome, InitAnswer, MaintenanceReport, SeedOutcome};
use index_data::{IndexResult, IndexProgress, SyncResult};
use ::tool_protocol::PathsSync;
use ::watch_sync::WatchSyncError;
use std::path::Path;
use std::time::Duration;

/// The server sends all index writes to one builder. A builder that cannot help answers `None`.
/// Folder keys come from `folder_key`. The default folder methods call their plain counterparts for
/// the server's own folder and decline a named folder so they never answer from the wrong index.
pub trait ProjectBuilder: Send + Sync {
    /// Have the index that answers `project_path` held, or its build queued, for a session anchored at
    /// `anchor_root`. Returns once the builder has answered (or given up), with its lifecycle outcome.
    fn ensure(&self, project_path: &Path, anchor_root: &Path) -> ProjectEnsureOutcome;

    /// The last freshness pushed for `root`, read locally without starting a client or doing IPC.
    fn freshness(&self, _root: &Path) -> Option<BuilderFreshness> {
        None
    }

    /// Run the lowest-priority window. A client never queues behind maintenance; at most it waits for
    /// the one step already running. `None` means this builder cannot help.
    fn run_maintenance(&self) -> Option<Result<MaintenanceReport, WatchSyncError>> {
        None
    }

    /// Sync `root` now and return when done, with the builder's whole sync result. `Ok(None)` means another writer
    /// process owns the root and syncs it: nothing was synced here. `None` means this builder cannot help.
    fn sync(&self, _root: &Path) -> Option<Result<Option<SyncResult>, WatchSyncError>> {
        None
    }

    /// Sync the named paths and return the accepted paths, refusals and changed file count.
    fn sync_paths(&self, _root: &Path, _paths: &[String]) -> Option<Result<PathsSync, WatchSyncError>> {
        None
    }

    /// Seed the worktree from its nearest indexed sibling.
    fn seed(&self, _project_path: &Path) -> Option<SeedOutcome> {
        None
    }

    /// Register a layer over its base or return the registry’s reason for refusing it.
    fn register(&self, _root: &Path, _base: &str, _kind: ProjectKind) -> Option<Result<RegisteredProject, WatchSyncError>> {
        None
    }

    /// Build a new index in the data folder the caller named.
    fn init(&self, _root: &Path, _folder: Option<&str>) -> Option<Result<InitAnswer, WatchSyncError>> {
        None
    }

    /// Rebuild from scratch. A quiet rebuild leaves the error log alone.
    fn index(&self, _root: &Path, _folder: Option<&str>, _quiet: bool) -> Option<Result<IndexResult, WatchSyncError>> {
        None
    }

    /// `init`, handing `progress` each of the build's progress reports in order, all of them before it returns. The
    /// default asks `init` and reports nothing, for a builder that has no reports to give.
    fn init_with_progress(
        &self,
        root: &Path,
        folder: Option<&str>,
        _progress: &mut dyn FnMut(&IndexProgress),
    ) -> Option<Result<InitAnswer, WatchSyncError>> {
        self.init(root, folder)
    }

    /// `index`, handing `progress` each of the rebuild's progress reports in order, all of them before it returns.
    /// The default asks `index` and reports nothing, as `init_with_progress`.
    fn index_with_progress(
        &self,
        root: &Path,
        folder: Option<&str>,
        quiet: bool,
        _progress: &mut dyn FnMut(&IndexProgress),
    ) -> Option<Result<IndexResult, WatchSyncError>> {
        self.index(root, folder, quiet)
    }

    /// Release and remove this index. A successful answer says whether a folder was deleted.
    fn remove_index(&self, _root: &Path, _folder: Option<&str>) -> Option<Result<bool, WatchSyncError>> {
        None
    }

    /// Catch up a held layer. The job continues if the caller times out.
    fn catch_up_layer(&self, _root: &Path, _timeout: Duration) -> Option<Result<CatchUpOutcome, WatchSyncError>> {
        None
    }

    /// Let go of `root`: the builder stops its watcher and frees its writer slot. Returns once it has.
    fn release(&self, root: &Path);

    /// `ensure` in the folder `folder` keys (None: the server's own). The default answers `ensure` for None and the
    /// default outcome (nothing to serve) for a named folder.
    fn ensure_in(&self, project_path: &Path, anchor_root: &Path, folder: Option<&str>) -> ProjectEnsureOutcome {
        match folder {
            None => self.ensure(project_path, anchor_root),
            Some(_) => ProjectEnsureOutcome::default(),
        }
    }

    /// `freshness` in the folder `folder` keys. The default answers `freshness` for None and `None` for a named folder.
    fn freshness_in(&self, root: &Path, folder: Option<&str>) -> Option<BuilderFreshness> {
        folder.is_none().then(|| self.freshness(root)).flatten()
    }

    /// `sync` in the folder `folder` keys. The default answers `sync` for None and `None` for a named folder.
    fn sync_in(&self, root: &Path, folder: Option<&str>) -> Option<Result<Option<SyncResult>, WatchSyncError>> {
        folder.is_none().then(|| self.sync(root)).flatten()
    }

    /// `sync_paths` in the folder `folder` keys. The default answers `sync_paths` for None and `None` for a named
    /// folder.
    fn sync_paths_in(
        &self,
        root: &Path,
        paths: &[String],
        folder: Option<&str>,
    ) -> Option<Result<PathsSync, WatchSyncError>> {
        folder.is_none().then(|| self.sync_paths(root, paths)).flatten()
    }

    /// `seed` in the folder `folder` keys. The default answers `seed` for None and `None` for a named folder.
    fn seed_in(&self, project_path: &Path, folder: Option<&str>) -> Option<SeedOutcome> {
        folder.is_none().then(|| self.seed(project_path)).flatten()
    }

    /// `release` in the folder `folder` keys. The default asks `release` for None and does nothing for a named
    /// folder, whose hold a builder that knows no other folder never took.
    fn release_in(&self, root: &Path, folder: Option<&str>) {
        if folder.is_none() {
            self.release(root);
        }
    }

    /// Stop the builder for good; a later `ensure` or `release` does nothing.
    fn stop(&self);
}
