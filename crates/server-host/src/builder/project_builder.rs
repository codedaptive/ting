//! What the server asks of the index builder.

use super::ProjectEnsureOutcome;
use std::path::Path;
use std::time::Duration;

/// The server's side of the index builder: the builder does every index write and the server is its only
/// client (docs/SPEC-ting-server.md item 9). An engine asks it to `ensure` when a call's index
/// is not already open and held, or may need a seed or rebuild. A tool asks it to `sync` a root or `sync_paths`
/// named paths of one through the session's fresh-sync handle. A CLI's request routed through the server asks the
/// folder forms (`ensure_in`, `freshness_in`, `sync_in`, `sync_paths_in`, `seed_in`) in the request's folder key, a
/// CLI's `project register` routed through the server asks it to `register` a root over a base, and a CLI's `init`,
/// `index` and `uninit` routed through the server ask it to `init_with_progress` a root, `index_with_progress`
/// (rebuild) it and `remove_index` it, each in the index folder the CLI names.
/// The engine's table asks it to `catch_up_layer` a stale layer of a root before each open of a root the table
/// does not hold in the server's own data folder, and to `release_in` each root whose row it lets go of, in that
/// row's folder key; the maintenance timer asks it to `run_maintenance`.
/// Whoever made the engine `stop`s it once the engine has shut down.
/// A builder that cannot help answers `None`.
///
/// A folder key (the `_in` forms' `folder`) is None for the server's own data folder, the one the plain forms use,
/// or the resolved name of another folder, as server-core's `folder_key` gives it. Each `_in` form's default asks
/// its plain form for None and cannot help for a named folder, so a builder that knows no other folder never
/// answers for one from the server's own.
pub trait ProjectBuilder: Send + Sync {
    fn queue_empty(&self) -> Option<bool> {
        None
    }

    /// Have the index that answers `project_path` held, or its build queued, for a session anchored at
    /// `anchor_root`. Returns once the builder has answered (or given up), with its lifecycle outcome.
    fn ensure(&self, project_path: &Path, anchor_root: &Path) -> ProjectEnsureOutcome;

    /// The last freshness pushed for `root`, read locally without starting a client or doing IPC.
    fn freshness(&self, _root: &Path) -> Option<::builder::BuilderFreshness> {
        None
    }

    /// Run the lowest-priority window. A client never queues behind maintenance; at most it waits for
    /// the one step already running. `None` means this builder cannot help.
    fn run_maintenance(&self) -> Option<Result<::builder::MaintenanceReport, ::watch_sync::WatchSyncError>> {
        None
    }

    /// Sync `root` now and return when done, with the builder's whole sync result. `Ok(None)` means another writer
    /// process owns the root and syncs it: nothing was synced here. `None` means this builder cannot help.
    fn sync(&self, _root: &Path) -> Option<Result<Option<::builder::SyncAnswer>, ::watch_sync::WatchSyncError>> {
        None
    }

    /// Sync the named root-relative `paths` of `root` now and return when done, with the builder's answer: the
    /// accepted paths, the refused ones each with its reason, and how many files the sync added, changed or removed.
    /// `None` means this builder cannot help.
    fn sync_paths(
        &self,
        _root: &Path,
        _paths: &[String],
    ) -> Option<Result<::builder::PathsSync, ::watch_sync::WatchSyncError>> {
        None
    }

    /// Seed the worktree `project_path` names from its nearest indexed sibling now and return when done, with the
    /// builder's outcome. `None` means this builder cannot help.
    fn seed(&self, _project_path: &Path) -> Option<::builder::SeedOutcome> {
        None
    }

    /// Register `root` over `base` as a `kind` layer now and return when done, with the record written, or the
    /// builder's failure (a refused base carries the registry's reason). `None` means this builder cannot help.
    fn register(
        &self,
        _root: &Path,
        _base: &str,
        _kind: ::builder::registry::ProjectKind,
    ) -> Option<Result<::builder::registry::RegisteredProject, ::watch_sync::WatchSyncError>> {
        None
    }

    /// Build a new index for `root` in the index folder `folder` (the CLI's raw `CCTING_DIR`, passed through
    /// untouched; None: the default folder) now and return when done, with the builder's init answer or its failure.
    /// `None` means this builder cannot help.
    fn init(
        &self,
        _root: &Path,
        _folder: Option<&str>,
    ) -> Option<Result<::builder::InitAnswer, ::watch_sync::WatchSyncError>> {
        None
    }

    /// Rebuild `root`'s index in the index folder `folder` (as `init`) from nothing now and return when done, with
    /// the rebuild's answer or the builder's failure; with `quiet`, the rebuild neither writes nor removes the
    /// folder's `errors.log`. `None` means this builder cannot help.
    fn index(
        &self,
        _root: &Path,
        _folder: Option<&str>,
        _quiet: bool,
    ) -> Option<Result<::builder::BuildAnswer, ::watch_sync::WatchSyncError>> {
        None
    }

    /// `init`, handing `progress` each of the build's progress reports in order, all of them before it returns. The
    /// default asks `init` and reports nothing, for a builder that has no reports to give.
    fn init_with_progress(
        &self,
        root: &Path,
        folder: Option<&str>,
        _progress: &mut dyn FnMut(&::builder::BuildProgress),
    ) -> Option<Result<::builder::InitAnswer, ::watch_sync::WatchSyncError>> {
        self.init(root, folder)
    }

    /// `index`, handing `progress` each of the rebuild's progress reports in order, all of them before it returns.
    /// The default asks `index` and reports nothing, as `init_with_progress`.
    fn index_with_progress(
        &self,
        root: &Path,
        folder: Option<&str>,
        quiet: bool,
        _progress: &mut dyn FnMut(&::builder::BuildProgress),
    ) -> Option<Result<::builder::BuildAnswer, ::watch_sync::WatchSyncError>> {
        self.index(root, folder, quiet)
    }

    /// Let go of `root`'s hold in the index folder `folder` (as `init`) and delete that index now, returning when
    /// done: `Ok(true)` when an index folder was deleted, or the builder's failure. `None` means this builder cannot
    /// help.
    fn remove_index(&self, _root: &Path, _folder: Option<&str>) -> Option<Result<bool, ::watch_sync::WatchSyncError>> {
        None
    }

    /// Have the builder catch the held layer `root` up now, waiting at most `timeout`, and return with its outcome:
    /// caught up, or timed out with the catch-up still going; a root it does not hold, one another process writes,
    /// or a failed catch-up is its error. `None` means this builder cannot help.
    fn catch_up_layer(
        &self,
        _root: &Path,
        _timeout: Duration,
    ) -> Option<Result<::builder::CatchUpOutcome, ::watch_sync::WatchSyncError>> {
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
    fn freshness_in(&self, root: &Path, folder: Option<&str>) -> Option<::builder::BuilderFreshness> {
        folder.is_none().then(|| self.freshness(root)).flatten()
    }

    /// `sync` in the folder `folder` keys. The default answers `sync` for None and `None` for a named folder.
    fn sync_in(
        &self,
        root: &Path,
        folder: Option<&str>,
    ) -> Option<Result<Option<::builder::SyncAnswer>, ::watch_sync::WatchSyncError>> {
        folder.is_none().then(|| self.sync(root)).flatten()
    }

    /// `sync_paths` in the folder `folder` keys. The default answers `sync_paths` for None and `None` for a named
    /// folder.
    fn sync_paths_in(
        &self,
        root: &Path,
        paths: &[String],
        folder: Option<&str>,
    ) -> Option<Result<::builder::PathsSync, ::watch_sync::WatchSyncError>> {
        folder.is_none().then(|| self.sync_paths(root, paths)).flatten()
    }

    /// `seed` in the folder `folder` keys. The default answers `seed` for None and `None` for a named folder.
    fn seed_in(&self, project_path: &Path, folder: Option<&str>) -> Option<::builder::SeedOutcome> {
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
