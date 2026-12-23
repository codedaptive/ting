use std::path::Path;
use std::sync::Arc;

use super::check_freshness_of::check_freshness_of;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use ::repo_state::{folder_watch_paths, FolderLineage};
use ::shared::git::default_vcs;
use ::watch_sync::WatchSyncError;
use ::watcher::LineageWatch;

pub(super) fn start_lineage_watch(
    shared: &Arc<ServiceShared>,
    key: &HoldKey,
    generation: u64,
    lineage: &FolderLineage,
) -> Option<LineageWatch> {
    let root = &key.root;
    let paths = folder_watch_paths(&default_vcs(), Path::new(root), lineage)
        .map_err(|error| shared.log(&format!("could not read lineage watch paths for {root}: {error:?}")))
        .ok()?;
    if paths.is_empty() {
        return None;
    }
    let weak = Arc::downgrade(shared);
    let key = key.clone();
    let on_change = move || {
        let Some(shared) = weak.upgrade() else { return };
        if !shared.lock().is_live(&key, generation) {
            return;
        }
        check_lineage_freshness(&shared, &key);
    };
    match LineageWatch::start(&paths, on_change) {
        Ok(watch) => {
            shared.log(&format!("Lineage watch active for {root}"));
            Some(watch)
        }
        Err(error) => {
            shared.log(&format!("could not start lineage watch for {root}: {error:?}"));
            None
        }
    }
}

pub(super) fn check_lineage_freshness(shared: &ServiceShared, key: &HoldKey) {
    match check_freshness_of(shared, key, &default_vcs()) {
        Ok(_) | Err(WatchSyncError::NotHeld(_)) => {}
        Err(error) => shared.log(&format!("could not check freshness of {}: {}", key.root, error.message())),
    }
}
