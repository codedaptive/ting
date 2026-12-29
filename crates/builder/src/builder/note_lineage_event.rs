use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use super::current_watch_paths::current_watch_paths;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use ::repo_state::Vcs;

pub(super) fn note_lineage_event(
    shared: &ServiceShared,
    key: &HoldKey,
    generation: u64,
    started: &[PathBuf],
    vcs: &dyn Vcs,
) -> bool {
    let paths_moved = current_watch_paths(vcs, Path::new(&key.root)).map_or(true, |now| now != started);
    let mut state = shared.lock();
    if !state.is_live(key, generation) {
        return false;
    }
    if let Some(hold) = state.holds.get_mut(key) {
        hold.head_moved.store(true, Ordering::SeqCst);
        hold.watch_stale |= paths_moved;
    }
    true
}
