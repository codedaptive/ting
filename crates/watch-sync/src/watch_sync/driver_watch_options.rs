use std::path::Path;
use std::sync::{Arc, Mutex};

use super::metadata_guard::metadata_guard;
use super::watch_sync_state::WatchSyncState;
use super::WatchSyncOptions;
use ::index::now_ms;
use ::watcher::WatchOptions;

pub(super) fn driver_watch_options(
    root: &Path,
    options: &WatchSyncOptions,
    state: &Arc<Mutex<WatchSyncState>>,
) -> WatchOptions {
    let seen = state.clone();
    let on_seen = Arc::new(move |rel: &str| seen.lock().unwrap_or_else(|e| e.into_inner()).see(rel, now_ms()));
    let is_unchanged = match (&options.indexed_record, options.metadata_guard) {
        (Some(lookup), true) => Some(metadata_guard(root.to_path_buf(), lookup.clone())),
        _ => None,
    };
    let is_recorded: Option<Arc<dyn Fn(&str) -> bool + Send + Sync>> = match options.indexed_record.clone() {
        Some(lookup) => Some(Arc::new(move |rel| lookup(rel).is_some())),
        None => None,
    };
    let (cleared, then) = (state.clone(), options.watch.on_degraded.clone());
    let on_degraded = Arc::new(move |reason: &str| {
        cleared.lock().unwrap_or_else(|e| e.into_inner()).pending.clear();
        if let Some(then) = &then {
            then(reason);
        }
    });
    WatchOptions { on_seen: Some(on_seen), is_unchanged, is_recorded, on_degraded: Some(on_degraded), ..options.watch.clone() }
}
