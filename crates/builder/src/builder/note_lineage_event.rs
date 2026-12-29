use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use super::current_watch_paths::current_watch_paths;
use super::hold_key::HoldKey;
use super::lineage_event::LineageEvent;
use super::service_shared::ServiceShared;
use ::repo_state::Vcs;

pub(super) fn note_lineage_event(
    shared: &ServiceShared,
    key: &HoldKey,
    generation: u64,
    arm: u64,
    started: &[PathBuf],
    vcs: &dyn Vcs,
) -> Option<LineageEvent> {
    let paths = current_watch_paths(vcs, Path::new(&key.root));
    let state = shared.lock();
    if !state.is_live(key, generation) {
        return None;
    }
    let hold = state.holds.get(key).filter(|hold| hold.lineage_arm == arm)?;
    hold.head_moved.store(true, Ordering::SeqCst);
    Some(match paths {
        Ok(now) if now == started => LineageEvent::Same,
        Ok(now) => LineageEvent::Moved(now),
        Err(_) => LineageEvent::Unreadable,
    })
}
