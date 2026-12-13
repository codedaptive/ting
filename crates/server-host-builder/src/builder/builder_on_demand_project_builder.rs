//! Start the client when a job needs it. Freshness and release only consult a running client.
//! Once stopped, the slot stays closed and every job reports that the builder is unavailable.

use super::builder_slot::{client, running, slot, BuilderSlot};
use super::project_ensure_outcome_from_sync::project_ensure_outcome_from_sync;
use super::{BuilderOnDemand, ProjectBuilder, ProjectEnsureOutcome};
use ::builder::registry::{ProjectKind, RegisteredProject};
use ::builder::{BuildAnswer, BuildProgress, BuilderFreshness, CatchUpOutcome, InitAnswer, SeedOutcome, SyncAnswer};
use ::tool_protocol::PathsSync;
use std::path::Path;
use std::time::Duration;

impl ProjectBuilder for BuilderOnDemand {
    fn ensure(&self, project_path: &Path, anchor_root: &Path) -> ProjectEnsureOutcome {
        self.ensure_in(project_path, anchor_root, None)
    }

    fn ensure_in(&self, project_path: &Path, anchor_root: &Path, folder: Option<&str>) -> ProjectEnsureOutcome {
        let Some(client) = client(self) else {
            return ProjectEnsureOutcome::default();
        };
        let anchor_root = anchor_root.to_string_lossy();
        project_ensure_outcome_from_sync(client.ensure_in(&project_path.to_string_lossy(), Some(&anchor_root), folder))
    }

    fn run_maintenance(&self) -> Option<Result<::builder::MaintenanceReport, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.run_maintenance())
    }

    fn sync(&self, root: &Path) -> Option<Result<Option<SyncAnswer>, ::watch_sync::WatchSyncError>> {
        self.sync_in(root, None)
    }

    fn sync_in(
        &self,
        root: &Path,
        folder: Option<&str>,
    ) -> Option<Result<Option<SyncAnswer>, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.sync_result_in(&root.to_string_lossy(), folder))
    }

    fn sync_paths(&self, root: &Path, paths: &[String]) -> Option<Result<PathsSync, ::watch_sync::WatchSyncError>> {
        self.sync_paths_in(root, paths, None)
    }

    fn sync_paths_in(
        &self,
        root: &Path,
        paths: &[String],
        folder: Option<&str>,
    ) -> Option<Result<PathsSync, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.sync_paths_in(&root.to_string_lossy(), paths, folder))
    }

    fn seed(&self, project_path: &Path) -> Option<SeedOutcome> {
        self.seed_in(project_path, None)
    }

    fn seed_in(&self, project_path: &Path, folder: Option<&str>) -> Option<SeedOutcome> {
        Some(client(self)?.seed_worktree_in(&project_path.to_string_lossy(), folder))
    }

    fn register(
        &self,
        root: &Path,
        base: &str,
        kind: ProjectKind,
    ) -> Option<Result<RegisteredProject, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.register(&root.to_string_lossy(), base, kind))
    }

    fn init(&self, root: &Path, folder: Option<&str>) -> Option<Result<InitAnswer, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.init_in(&root.to_string_lossy(), folder))
    }

    fn index(
        &self,
        root: &Path,
        folder: Option<&str>,
        quiet: bool,
    ) -> Option<Result<BuildAnswer, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.index_in(&root.to_string_lossy(), folder, quiet))
    }

    fn init_with_progress(
        &self,
        root: &Path,
        folder: Option<&str>,
        progress: &mut dyn FnMut(&BuildProgress),
    ) -> Option<Result<InitAnswer, ::watch_sync::WatchSyncError>> {
        let root = root.to_string_lossy();
        Some(client(self)?.init_in_with_progress(&root, folder, &mut |p| progress(&BuildProgress::from(p))))
    }

    fn index_with_progress(
        &self,
        root: &Path,
        folder: Option<&str>,
        quiet: bool,
        progress: &mut dyn FnMut(&BuildProgress),
    ) -> Option<Result<BuildAnswer, ::watch_sync::WatchSyncError>> {
        let root = root.to_string_lossy();
        Some(client(self)?.index_in_with_progress(&root, folder, quiet, &mut |p| progress(&BuildProgress::from(p))))
    }

    fn remove_index(&self, root: &Path, folder: Option<&str>) -> Option<Result<bool, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.remove_index_in(&root.to_string_lossy(), folder))
    }

    fn catch_up_layer(
        &self,
        root: &Path,
        timeout: Duration,
    ) -> Option<Result<CatchUpOutcome, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.catch_up_layer(&root.to_string_lossy(), timeout))
    }

    fn freshness(&self, root: &Path) -> Option<BuilderFreshness> {
        self.freshness_in(root, None)
    }

    fn freshness_in(&self, root: &Path, folder: Option<&str>) -> Option<BuilderFreshness> {
        running(self)?.freshness_in(&root.to_string_lossy(), folder)
    }

    fn release(&self, root: &Path) {
        self.release_in(root, None)
    }

    fn release_in(&self, root: &Path, folder: Option<&str>) {
        if let Some(client) = running(self) {
            client.release_in(&root.to_string_lossy(), folder);
        }
    }

    fn stop(&self) {
        let previous = std::mem::replace(&mut *slot(self), BuilderSlot::Stopped);
        if let BuilderSlot::Running(client) = previous {
            client.stop();
        }
    }
}
