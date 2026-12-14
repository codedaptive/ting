//! `driver_watch_options`: the watcher's options with the driver's hooks in place.

use std::path::Path;
use std::sync::{Arc, Mutex};

use watch_sync_metadata::metadata_guard;
use watch_sync_schedule::WatchSyncState;
use super::WatchSyncOptions;
use index_time::epoch_ms;
use watcher_policy::WatchOptions;

/// `options.watch` with:
/// - `on_seen` marking each source event pending in `state` (wall clock);
/// - `is_unchanged` the metadata guard when `options.metadata_guard` is on and a record lookup is given (else none);
/// - `on_degraded` clearing the pending files before it passes the reason on, as every degrade in the fork stops
///   the watcher and so clears them: the watcher's own degrade (resources exhausted, the folder gone) drops the
///   burst those files were in, so no sync would ever clear them, and the degrade reason is the banner from then on.
///   The driver's own degrades call it too (their state is already cleared).
pub fn driver_watch_options(
    sources: Arc<dyn source_api::SourceRead + Send + Sync>,
    root: &Path,
    options: &WatchSyncOptions,
    state: &Arc<Mutex<WatchSyncState>>,
) -> WatchOptions {
    let seen = state.clone();
    let on_seen = Arc::new(move |rel: &str| seen.lock().unwrap_or_else(|e| e.into_inner()).see(rel, epoch_ms(std::time::SystemTime::now())));
    let is_unchanged = match (&options.indexed_record, options.metadata_guard) {
        (Some(lookup), true) => Some(metadata_guard(sources, root.to_path_buf(), lookup.clone())),
        _ => None,
    };
    let (cleared, then) = (state.clone(), options.watch.on_degraded.clone());
    let on_degraded = Arc::new(move |reason: &str| {
        cleared.lock().unwrap_or_else(|e| e.into_inner()).clear_pending();
        if let Some(then) = &then {
            then(reason);
        }
    });
    WatchOptions { on_seen: Some(on_seen), is_unchanged, on_degraded: Some(on_degraded), ..options.watch.clone() }
}
