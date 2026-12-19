use std::path::Path;
use std::sync::{Arc, OnceLock};

use super::hold_key::HoldKey;
use super::pre_install_buffer::PreInstallBuffer;
use super::queue_watch_sync::queue_watch_sync;
use super::service_shared::ServiceShared;
use ::index::{new_index_result, SyncResult};
use ::store::Store;
use ::watcher::project_index::project_scan_config_in;
use ::watch_sync::SyncRunner;
use ::watcher::WatchStartError;
use ::watch_sync::WatchSync;

pub(super) fn start_hold_watch(
    shared: &Arc<ServiceShared>,
    root: &Path,
    key: &HoldKey,
    generation: u64,
    records: &Arc<OnceLock<Arc<Store>>>,
    buffer: &Arc<PreInstallBuffer>,
) -> Option<WatchSync> {
    let mut options = (shared.options.watch_options)();
    if let Some(name) = key.folder.clone() {
        let root = root.to_path_buf();
        options.watch.scan_config = Some(Arc::new(move || project_scan_config_in(&root, &name)));
    }
    let records = records.clone();
    options.indexed_record =
        Some(Arc::new(move |rel: &str| records.get().and_then(|store| store.file_by_path(rel).ok().flatten())));
    let weak = Arc::downgrade(shared);
    let owned_key = key.clone();
    let buffer = buffer.clone();
    let runner: SyncRunner = Box::new(move |changes, _scope| {
        if buffer.offer(changes) {
            return Ok(buffered());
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

fn buffered() -> SyncResult {
    SyncResult {
        success: true,
        cancelled: false,
        files_checked: 0,
        added: Vec::new(),
        modified: Vec::new(),
        removed: Vec::new(),
        unchanged: 0,
        failed: Vec::new(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction: new_index_result(0, 0.0),
        warnings: Vec::new(),
    }
}
