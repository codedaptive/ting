use crate::hold::HoldKey;
use crate::service_shared::ServiceShared;
use crate::service_state::ServiceState;
use crate::wait::await_job;
use builder_queue::JobKind;
use index_sync::SyncResult;
use std::path::Path;
use std::sync::{Arc, Weak};
use std::time::Duration;
use store_handle::Store;
use watch_sync_driver::{SyncRunner, WatchSync};
use watch_sync_errors::WatchSyncError;
use watcher_scope::project_index::project_scan_config_in;
use watcher_bursts::ChangeSet;
use watcher_events::WatchStartError;

/// Starts a `WatchSync` on `root` with the service's watch options, whose runner queues each change set as a
/// `watch-sync` job of the hold `key` and waits for it (`queue_watch_sync`), never syncing itself: every write is a
/// job, in the queue's order. For a named folder (`key.folder`) the watcher's scan config is
/// `project_scan_config_in` with that name, built again each time the watcher asks (so scope edits are still read),
/// so it skips that index folder (SPEC rule 39); the default folder keeps the options' own. The unchanged-metadata guard reads `store`'s records (it is on where the options turn it on,
/// Windows by default). `None` when the watcher does not start: the policy turned watching off, or it failed; the
/// reason is logged, and the root is still held (syncs and catch-ups run, nothing follows edits).
pub fn start_hold_watch(
    shared: &Arc<ServiceShared>,
    root: &Path,
    key: &HoldKey,
    generation: u64,
    store: &Arc<Store>,
) -> Option<WatchSync> {
    let mut options = (shared.options.watch_options)();
    if let Some(name) = key.folder.clone() {
        let root = root.to_path_buf();
        options.watch.scan_config = Some(Arc::new(move || project_scan_config_in(&root, &name)));
    }
    let records = store.clone();
    options.indexed_record = Some(Arc::new(move |rel: &str| records.file_by_path(rel).ok().flatten()));
    let weak = Arc::downgrade(shared);
    let owned_key = key.clone();
    let runner: SyncRunner = Box::new(move |changes, _scope| queue_watch_sync(&weak, &owned_key, generation, changes));
    let key = &key.root;
    match WatchSync::start(root, options, runner) {
        Ok(watch) => {
            shared.log(&format!("File watcher active for {key} — graph will auto-sync on changes"));
            Some(watch)
        }
        Err(WatchStartError::Disabled(reason)) => {
            shared.log(&format!("File watcher disabled for {key} — {reason}."));
            None
        }
        Err(WatchStartError::Degraded(reason) | WatchStartError::Failed(reason)) => {
            shared.log(&format!("File watcher could not start for {key}: {reason}"));
            None
        }
    }
}

/// The `SyncRunner` body of a hold's `WatchSync`: queues a `watch-sync` job for `changes` (the paths it names, or
/// none for a full rescan) and waits for it, so the driver's retry, degrade and pending files work on the job's
/// outcome as on a sync of its own. Fails as released, without queuing, once the hold of `key` and `generation`
/// is released or the service is gone; a release while the job waits stops the wait the same way, so stopping the
/// watcher never waits behind the queue.
pub(crate) fn queue_watch_sync(
    shared: &Weak<ServiceShared>,
    key: &HoldKey,
    generation: u64,
    changes: &ChangeSet,
) -> Result<SyncResult, WatchSyncError> {
    let released = || format!("{} was released by the index builder", key.root);
    let Some(shared) = shared.upgrade() else {
        return Err(WatchSyncError::Failed(released()));
    };
    let paths: Vec<String> = if changes.full_rescan {
        Vec::new()
    } else {
        let mut paths: Vec<String> =
            changes.added.iter().chain(&changes.changed).chain(&changes.removed).cloned().collect();
        paths.sort();
        paths.dedup();
        paths
    };
    let mut state = shared.lock();
    if !state.is_live(key, generation) {
        return Err(WatchSyncError::Failed(released()));
    }
    let id = state
        .queue
        .enqueue(JobKind::WatchSync, &key.root, key.folder.as_deref(), &paths)
        .map_err(|e| WatchSyncError::Failed(e.to_string()))?;
    shared.notify();
    let abandon = |state: &ServiceState| (!state.is_live(key, generation)).then(released);
    let (_state, outcome) = await_job(&shared, state, &id, &abandon);
    outcome?.ok_or_else(|| WatchSyncError::Failed("the watch-sync job gave no result".into()))
}

/// How long the wait for another handle sleeps between tries: a re-arm holds one for the moment of a watcher start,
/// and announces when it lets go, so this only bounds a missed wake-up.
const RECHECK: Duration = Duration::from_millis(10);

/// Stops `watch` (its watcher and its driver, waiting for both; see `WatchSync::stop`) once it is the last handle: a
/// re-arm running on a request thread (`rearm_watch`) holds another until it ends. Called with the service's lock
/// released, since stopping waits for the driver, which may be waiting on the service.
pub fn stop_watch(shared: &ServiceShared, watch: Arc<WatchSync>) {
    let mut watch = watch;
    loop {
        match Arc::try_unwrap(watch) {
            Ok(mut last) => return last.stop(),
            Err(shared_watch) => {
                watch = shared_watch;
                drop(shared.wait(shared.lock(), RECHECK));
            }
        }
    }
}
