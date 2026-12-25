use super::ProjectEnsureOutcome;
use ::server_core::protocol::{LayerState, QueuePlace};
use std::path::Path;
use std::time::Instant;

pub trait ProjectBuilder: Send + Sync {
    fn layer_state_in(&self, _root: &Path, _folder: Option<&str>, _ask: bool) -> Option<LayerState> {
        None
    }

    fn queue_place_in(&self, _root: &Path, _folder: Option<&str>, _ask: bool) -> Option<QueuePlace> {
        None
    }

    fn layer_state_by(&self, root: &Path, folder: Option<&str>, _by: Instant) -> Option<LayerState> {
        self.layer_state_in(root, folder, false)
    }

    fn queue_place_by(&self, root: &Path, folder: Option<&str>, _by: Instant) -> Option<QueuePlace> {
        self.queue_place_in(root, folder, false)
    }

    fn session_start_in(&self, _project_path: &Path, _folder: Option<&str>) {}

    fn queue_empty(&self) -> Option<bool> {
        None
    }

    fn ensure(&self, project_path: &Path, anchor_root: &Path) -> ProjectEnsureOutcome;

    fn freshness(&self, _root: &Path) -> Option<::builder::BuilderFreshness> {
        None
    }

    fn run_maintenance(&self) -> Option<Result<::builder::MaintenanceReport, ::watch_sync::WatchSyncError>> {
        None
    }

    fn sync(&self, _root: &Path) -> Option<Result<::builder::SyncAnswer, ::watch_sync::WatchSyncError>> {
        None
    }

    fn sync_paths(
        &self,
        _root: &Path,
        _paths: &[String],
    ) -> Option<Result<::builder::PathsSync, ::watch_sync::WatchSyncError>> {
        None
    }

    fn seed(&self, _project_path: &Path) -> Option<::builder::SeedOutcome> {
        None
    }

    fn register(
        &self,
        _root: &Path,
        _base: &str,
        _kind: ::builder::registry::ProjectKind,
        _folder: Option<&str>,
    ) -> Option<Result<::builder::registry::RegisteredProject, ::watch_sync::WatchSyncError>> {
        None
    }

    fn init(
        &self,
        _root: &Path,
        _folder: Option<&str>,
    ) -> Option<Result<::builder::InitAnswer, ::watch_sync::WatchSyncError>> {
        None
    }

    fn index(
        &self,
        _root: &Path,
        _folder: Option<&str>,
        _quiet: bool,
    ) -> Option<Result<::builder::BuildAnswer, ::watch_sync::WatchSyncError>> {
        None
    }

    fn init_with_progress(
        &self,
        root: &Path,
        folder: Option<&str>,
        _progress: &mut dyn FnMut(&::builder::BuildProgress),
    ) -> Option<Result<::builder::InitAnswer, ::watch_sync::WatchSyncError>> {
        self.init(root, folder)
    }

    fn index_with_progress(
        &self,
        root: &Path,
        folder: Option<&str>,
        quiet: bool,
        _progress: &mut dyn FnMut(&::builder::BuildProgress),
    ) -> Option<Result<::builder::BuildAnswer, ::watch_sync::WatchSyncError>> {
        self.index(root, folder, quiet)
    }

    fn remove_index(
        &self,
        _root: &Path,
        _folder: Option<&str>,
    ) -> Option<Result<::builder::RemoveAnswer, ::watch_sync::WatchSyncError>> {
        None
    }

    fn catch_up_start(
        &self,
        _root: &Path,
        _folder: Option<&str>,
    ) -> Option<Result<(), ::watch_sync::WatchSyncError>> {
        None
    }

    fn release(&self, root: &Path);

    fn ensure_in(&self, project_path: &Path, anchor_root: &Path, folder: Option<&str>) -> ProjectEnsureOutcome {
        match folder {
            None => self.ensure(project_path, anchor_root),
            Some(_) => ProjectEnsureOutcome::default(),
        }
    }

    fn freshness_in(&self, root: &Path, folder: Option<&str>) -> Option<::builder::BuilderFreshness> {
        folder.is_none().then(|| self.freshness(root)).flatten()
    }

    fn sync_in(
        &self,
        root: &Path,
        folder: Option<&str>,
    ) -> Option<Result<::builder::SyncAnswer, ::watch_sync::WatchSyncError>> {
        folder.is_none().then(|| self.sync(root)).flatten()
    }

    fn sync_paths_in(
        &self,
        root: &Path,
        paths: &[String],
        folder: Option<&str>,
    ) -> Option<Result<::builder::PathsSync, ::watch_sync::WatchSyncError>> {
        folder.is_none().then(|| self.sync_paths(root, paths)).flatten()
    }

    fn seed_in(&self, project_path: &Path, folder: Option<&str>) -> Option<::builder::SeedOutcome> {
        folder.is_none().then(|| self.seed(project_path)).flatten()
    }

    fn release_in(&self, root: &Path, folder: Option<&str>) {
        if folder.is_none() {
            self.release(root);
        }
    }

    fn stop(&self);
}
