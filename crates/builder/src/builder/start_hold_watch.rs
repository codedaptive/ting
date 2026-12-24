use std::path::Path;
use std::sync::{Arc, Weak};

use super::await_job::await_job;
use super::buffered_answer::buffered_answer;
use super::hold_key::HoldKey;
use super::job_outcome::JobOutcome;
use super::pre_install_buffer::PreInstallBuffer;
use super::queue_watch_sync::queue_watch_sync;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::store_use::{StoreUse, WATCHER_HOLDER};
use ::watcher::project_index::project_scan_config_in;
use ::watch_sync::SyncRunner;
use ::watcher::WatchStartError;
use ::watch_sync::{WatchSync, WatchSyncError};

pub(super) fn start_hold_watch(
    shared: &Arc<ServiceShared>,
    root: &Path,
    key: &HoldKey,
    generation: u64,
    buffer: &Arc<PreInstallBuffer>,
) -> Option<WatchSync> {
    let mut options = (shared.options.watch_options)();
    if let Some(name) = key.folder.clone() {
        let root = root.to_path_buf();
        options.watch.scan_config = Some(Arc::new(move || project_scan_config_in(&root, &name)));
    }
    let weak = Arc::downgrade(shared);
    let owned_key = key.clone();
    let (record_shared, record_key) = (weak.clone(), owned_key.clone());
    options.indexed_record = Some(Arc::new(move |rel: &str| {
        let shared = record_shared.upgrade()?;
        let store = StoreUse::take(&shared, &record_key, WATCHER_HOLDER)?;
        store.file_by_path(rel).ok().flatten()
    }));
    let buffer = buffer.clone();
    let runner: SyncRunner = Box::new(move |changes, _scope| {
        if buffer.offer(changes) {
            return buffered_answer(buffer.wait_settled(), |id| await_replay(&weak, &owned_key, generation, id));
        }
        queue_watch_sync(&weak, &owned_key, generation, changes)
    });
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

fn await_replay(shared: &Weak<ServiceShared>, key: &HoldKey, generation: u64, id: &str) -> JobOutcome {
    let released = || format!("{} was released by the index builder", key.root);
    let Some(shared) = shared.upgrade() else {
        return Err(WatchSyncError::Failed(released()));
    };
    let state = shared.lock();
    let abandon = |state: &ServiceState| (!state.is_live(key, generation)).then(released);
    let (_state, outcome) = await_job(&shared, state, id, &abandon);
    outcome
}
