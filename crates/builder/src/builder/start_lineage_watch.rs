use std::path::Path;
use std::sync::Arc;

use super::check_freshness_of::check_freshness_of;
use super::hold_key::HoldKey;
use super::note_lineage_event::note_lineage_event;
use super::queue_branch_moves::queue_branch_moves;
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
    let started = paths.clone();
    let on_change = move || {
        let Some(shared) = weak.upgrade() else { return };
        if note_lineage_event(&shared, &key, generation, &started, &default_vcs()) {
            check_lineage_freshness(&shared, &key);
        }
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
    let vcs = default_vcs();
    match check_freshness_of(shared, key, &vcs) {
        Ok(_) | Err(WatchSyncError::NotHeld(_)) => {}
        Err(error) => shared.log(&format!("could not check freshness of {}: {}", key.root, error.message())),
    }
    queue_branch_moves(shared, Path::new(&key.root), &vcs);
}
