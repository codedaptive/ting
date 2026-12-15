//! Start the client when a job needs it. Freshness and release only consult a running client.
//! Once stopped, the slot stays closed and every job reports that the builder is unavailable.

use super::builder_slot::{client, running, slot, BuilderSlot};
use super::BuilderOnDemand;
use server_builder_api::ProjectBuilder;
use builder_protocol::EnsureOutcome;
use index_data::ProjectKind;
use ::builder_protocol::{BuilderFreshness, CatchUpOutcome, InitAnswer, SeedOutcome};
use index_data::{IndexResult, IndexProgress, SyncResult};
use ::tool_protocol::PathsSync;
use std::path::Path;
use std::time::Duration;

impl ProjectBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync> for BuilderOnDemand {
    fn ensure(&self, project_path: &Path, anchor_root: &Path) -> EnsureOutcome {
        self.ensure_in(project_path, anchor_root, None)
    }

    fn ensure_in(&self, project_path: &Path, anchor_root: &Path, folder: Option<&str>) -> EnsureOutcome {
        let Some(client) = client(self) else {
            return server_builder_api::NO_INDEX;
        };
        let anchor_root = anchor_root.to_string_lossy();
        client.ensure_in(&project_path.to_string_lossy(), Some(&anchor_root), folder)
    }

    fn run_maintenance(&self) -> Option<Result<::builder_protocol::MaintenanceReport, ::watch_sync_errors::WatchSyncError>> {
        Some(client(self)?.run_maintenance())
    }

    fn sync(&self, root: &Path) -> Option<Result<Option<SyncResult>, ::watch_sync_errors::WatchSyncError>> {
        self.sync_in(root, None)
    }

    fn sync_in(
        &self,
        root: &Path,
        folder: Option<&str>,
    ) -> Option<Result<Option<SyncResult>, ::watch_sync_errors::WatchSyncError>> {
        Some(client(self)?.sync_result_in(&root.to_string_lossy(), folder))
    }

    fn sync_paths(&self, root: &Path, paths: &[String]) -> Option<Result<PathsSync, ::watch_sync_errors::WatchSyncError>> {
        self.sync_paths_in(root, paths, None)
    }

    fn sync_paths_in(
        &self,
        root: &Path,
        paths: &[String],
        folder: Option<&str>,
    ) -> Option<Result<PathsSync, ::watch_sync_errors::WatchSyncError>> {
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
    ) -> Option<Result<serde_json::Value, ::watch_sync_errors::WatchSyncError>> {
        Some(client(self)?.register(&root.to_string_lossy(), base, kind).and_then(|record| {
            serde_json::to_value(record).map_err(|e| watch_sync_errors::WatchSyncError::Failed(e.to_string()))
        }))
    }

    fn init(&self, root: &Path, folder: Option<&str>) -> Option<Result<InitAnswer, ::watch_sync_errors::WatchSyncError>> {
        Some(client(self)?.init_in(&root.to_string_lossy(), folder))
    }

    fn index(
        &self,
        root: &Path,
        folder: Option<&str>,
        quiet: bool,
    ) -> Option<Result<IndexResult, ::watch_sync_errors::WatchSyncError>> {
        Some(client(self)?.index_in(&root.to_string_lossy(), folder, quiet))
    }

    fn init_with_progress(
        &self,
        root: &Path,
        folder: Option<&str>,
        progress: &mut dyn FnMut(&IndexProgress),
    ) -> Option<Result<InitAnswer, ::watch_sync_errors::WatchSyncError>> {
        let root = root.to_string_lossy();
        Some(client(self)?.init_in_with_progress(&root, folder, progress))
    }

    fn index_with_progress(
        &self,
        root: &Path,
        folder: Option<&str>,
        quiet: bool,
        progress: &mut dyn FnMut(&IndexProgress),
    ) -> Option<Result<IndexResult, ::watch_sync_errors::WatchSyncError>> {
        let root = root.to_string_lossy();
        Some(client(self)?.index_in_with_progress(&root, folder, quiet, progress))
    }

    fn remove_index(&self, root: &Path, folder: Option<&str>) -> Option<Result<bool, ::watch_sync_errors::WatchSyncError>> {
        Some(client(self)?.remove_index_in(&root.to_string_lossy(), folder))
    }

    fn catch_up_layer(
        &self,
        root: &Path,
        timeout: Duration,
    ) -> Option<Result<CatchUpOutcome, ::watch_sync_errors::WatchSyncError>> {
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
