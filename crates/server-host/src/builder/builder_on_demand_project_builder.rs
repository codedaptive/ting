use super::builder_slot::BuilderSlot;
use super::project_ensure_outcome_from_sync::project_ensure_outcome_from_sync;
use super::{BuilderOnDemand, ProjectBuilder, ProjectEnsureOutcome};
use ::builder_process::BuilderClient;
use ::builder::registry::{ProjectKind, RegisteredProject};
use ::builder::{BuildAnswer, BuildProgress, BuilderFreshness, InitAnswer, PathsSync, SeedOutcome, SyncAnswer};
use ::server_core::protocol::{LayerState, QueuePlace};
use std::path::Path;
use std::sync::{Arc, MutexGuard};
use std::time::Instant;

impl ProjectBuilder for BuilderOnDemand {
    /// `ensure_in` in the server's own folder.
    fn ensure(&self, project_path: &Path, anchor_root: &Path) -> ProjectEnsureOutcome {
        self.ensure_in(project_path, anchor_root, None)
    }

    /// Starts the client on the first call (`BuilderClient::start` never fails and returns once the child is
    /// spawned, so it runs under the slot's lock and two first calls start one client), then asks it
    /// (`BuilderClient::ensure_in`, in `folder`) and translates its answer. After `stop`, answers the default
    /// outcome (nothing to serve).
    fn ensure_in(&self, project_path: &Path, anchor_root: &Path, folder: Option<&str>) -> ProjectEnsureOutcome {
        let Some(client) = client(self) else {
            return ProjectEnsureOutcome::default();
        };
        let anchor_root = anchor_root.to_string_lossy();
        project_ensure_outcome_from_sync(client.ensure_in(&project_path.to_string_lossy(), Some(&anchor_root), folder))
    }

    /// Starts the client if needed, then asks for the builder's lowest-priority window.
    fn run_maintenance(&self) -> Option<Result<::builder::MaintenanceReport, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.run_maintenance())
    }

    /// `sync_in` in the server's own folder.
    fn sync(&self, root: &Path) -> Option<Result<Option<SyncAnswer>, ::watch_sync::WatchSyncError>> {
        self.sync_in(root, None)
    }

    /// Starts the client if needed, then asks the builder to sync `root` in `folder` now and waits for its whole
    /// result (`BuilderClient::sync_result_in`). A root another writer process owns answers `Ok(None)`: that process
    /// syncs it. After `stop`, answers `None`.
    fn sync_in(
        &self,
        root: &Path,
        folder: Option<&str>,
    ) -> Option<Result<Option<SyncAnswer>, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.sync_result_in(&root.to_string_lossy(), folder))
    }

    /// `sync_paths_in` in the server's own folder.
    fn sync_paths(&self, root: &Path, paths: &[String]) -> Option<Result<PathsSync, ::watch_sync::WatchSyncError>> {
        self.sync_paths_in(root, paths, None)
    }

    /// Starts the client if needed, then asks the builder to sync the named `paths` of `root` in `folder` now and
    /// waits for its answer, with no timeout (`BuilderClient::sync_paths_in`, as `sync_in`). After `stop`, answers
    /// `None`.
    fn sync_paths_in(
        &self,
        root: &Path,
        paths: &[String],
        folder: Option<&str>,
    ) -> Option<Result<PathsSync, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.sync_paths_in(&root.to_string_lossy(), paths, folder))
    }

    /// `seed_in` in the server's own folder.
    fn seed(&self, project_path: &Path) -> Option<SeedOutcome> {
        self.seed_in(project_path, None)
    }

    /// Starts the client if needed, then asks the builder to seed the worktree `project_path` names in `folder` and
    /// waits for its outcome, with no timeout (`BuilderClient::seed_worktree_in` never fails). After `stop`, answers
    /// `None`.
    fn seed_in(&self, project_path: &Path, folder: Option<&str>) -> Option<SeedOutcome> {
        Some(client(self)?.seed_worktree_in(&project_path.to_string_lossy(), folder))
    }

    fn register(
        &self,
        root: &Path,
        base: &str,
        kind: ProjectKind,
        folder: Option<&str>,
    ) -> Option<Result<RegisteredProject, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.register_in(&root.to_string_lossy(), base, kind, folder))
    }

    /// Starts the client if needed, then asks the builder to build `root`'s new index in `folder` and waits for its
    /// answer, with no timeout (`BuilderClient::init_in`). After `stop`, answers `None`.
    fn init(&self, root: &Path, folder: Option<&str>) -> Option<Result<InitAnswer, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.init_in(&root.to_string_lossy(), folder))
    }

    /// Starts the client if needed, then asks the builder to rebuild `root`'s index in `folder` and waits for its
    /// answer, with no timeout (`BuilderClient::index_in`). After `stop`, answers `None`.
    fn index(
        &self,
        root: &Path,
        folder: Option<&str>,
        quiet: bool,
    ) -> Option<Result<BuildAnswer, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.index_in(&root.to_string_lossy(), folder, quiet))
    }

    /// `init`, through `BuilderClient::init_in_with_progress`: each of the build's progress reports reaches `progress`
    /// as a `BuildProgress`, in order, before the answer. After `stop`, answers `None` and reports nothing.
    fn init_with_progress(
        &self,
        root: &Path,
        folder: Option<&str>,
        progress: &mut dyn FnMut(&BuildProgress),
    ) -> Option<Result<InitAnswer, ::watch_sync::WatchSyncError>> {
        let root = root.to_string_lossy();
        Some(client(self)?.init_in_with_progress(&root, folder, &mut |p| progress(&BuildProgress::from(p))))
    }

    /// `index`, through `BuilderClient::index_in_with_progress`: each of the rebuild's progress reports reaches
    /// `progress` as a `BuildProgress`, in order, before the answer. After `stop`, answers `None` and reports nothing.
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

    /// Starts the client if needed, then asks the builder to let go of `root` in `folder` and delete that index, and
    /// waits for its answer, with no timeout (`BuilderClient::remove_index_in`). After `stop`, answers `None`.
    fn remove_index(&self, root: &Path, folder: Option<&str>) -> Option<Result<bool, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.remove_index_in(&root.to_string_lossy(), folder))
    }

    fn catch_up_start(&self, root: &Path, folder: Option<&str>) -> Option<Result<(), ::watch_sync::WatchSyncError>> {
        Some(client(self)?.catch_up_start_in(&root.to_string_lossy(), folder))
    }

    fn session_start_in(&self, project_path: &Path, folder: Option<&str>) {
        if let Some(client) = client(self) {
            let _ = client.session_start_in(&project_path.to_string_lossy(), folder);
        }
    }

    fn layer_state_in(&self, root: &Path, folder: Option<&str>, ask: bool) -> Option<LayerState> {
        running(self)?.layer_state_in(&root.to_string_lossy(), folder, ask).ok()?.map(layer_state)
    }

    fn layer_state_by(&self, root: &Path, folder: Option<&str>, by: Instant) -> Option<LayerState> {
        running(self)?.layer_state_by(&root.to_string_lossy(), folder, by).ok()?.map(layer_state)
    }

    fn queue_place_in(&self, root: &Path, folder: Option<&str>, ask: bool) -> Option<QueuePlace> {
        running(self)?.queue_place_in(&root.to_string_lossy(), folder, ask).ok().map(queue_place)
    }

    fn queue_place_by(&self, root: &Path, folder: Option<&str>, by: Instant) -> Option<QueuePlace> {
        running(self)?.queue_place_by(&root.to_string_lossy(), folder, by).ok().map(queue_place)
    }

    /// `freshness_in` in the server's own folder.
    fn freshness(&self, root: &Path) -> Option<BuilderFreshness> {
        self.freshness_in(root, None)
    }

    /// Reads a running client's pushed state for `root` in `folder` only (`BuilderClient::freshness_in`): no client
    /// start and no builder round trip.
    fn freshness_in(&self, root: &Path, folder: Option<&str>) -> Option<BuilderFreshness> {
        running(self)?.freshness_in(&root.to_string_lossy(), folder)
    }

    /// `release_in` in the server's own folder.
    fn release(&self, root: &Path) {
        self.release_in(root, None)
    }

    /// `BuilderClient::release_in` of `root` in `folder` on a started client; a client not started (or stopped)
    /// holds nothing.
    fn release_in(&self, root: &Path, folder: Option<&str>) {
        if let Some(client) = running(self) {
            client.release_in(&root.to_string_lossy(), folder);
        }
    }

    /// Marks the slot stopped, then `BuilderClient::stop` on the client it held, if one was started.
    fn stop(&self) {
        let previous = std::mem::replace(&mut *slot(self), BuilderSlot::Stopped);
        if let BuilderSlot::Running(client) = previous {
            client.stop();
        }
    }
}

/// Both first-use paths start under the slot lock so concurrent calls share one client.
fn client(builder: &BuilderOnDemand) -> Option<Arc<BuilderClient>> {
    let mut slot = slot(builder);
    match &*slot {
        BuilderSlot::Stopped => None,
        BuilderSlot::Running(client) => Some(client.clone()),
        BuilderSlot::Idle => {
            let client = Arc::new(BuilderClient::start(builder.options.clone()));
            *slot = BuilderSlot::Running(client.clone());
            Some(client)
        }
    }
}

/// The client of a running slot, with the slot's lock let go; None when idle or stopped. Starts nothing.
fn running(builder: &BuilderOnDemand) -> Option<Arc<BuilderClient>> {
    match &*slot(builder) {
        BuilderSlot::Running(client) => Some(client.clone()),
        BuilderSlot::Idle | BuilderSlot::Stopped => None,
    }
}

/// The builder's slot, through a poisoned lock too: the slot is replaced whole, so it is never left half-written.
fn slot(builder: &BuilderOnDemand) -> MutexGuard<'_, BuilderSlot> {
    builder.slot.lock().unwrap_or_else(|e| e.into_inner())
}

fn layer_state(value: ::builder::LayerState) -> LayerState {
    match value {
        ::builder::LayerState::Queued => LayerState::Queued,
        ::builder::LayerState::Running => LayerState::Running,
        ::builder::LayerState::Failed { message } => LayerState::Failed { message },
        ::builder::LayerState::Built => LayerState::Built,
        ::builder::LayerState::OlderFormat => LayerState::OlderFormat,
    }
}

fn queue_place(value: ::builder::QueuePlace) -> QueuePlace {
    match value {
        ::builder::QueuePlace::Queued { jobs_ahead, cold_builds_ahead } => {
            QueuePlace::Queued { jobs_ahead, cold_builds_ahead }
        }
        ::builder::QueuePlace::Running => QueuePlace::Running,
        ::builder::QueuePlace::NotQueued => QueuePlace::NotQueued,
        ::builder::QueuePlace::OlderFormat => QueuePlace::OlderFormat,
    }
}
