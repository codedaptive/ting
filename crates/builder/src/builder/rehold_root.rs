use std::path::Path;
use std::time::Duration;

use super::cold_build_root::cold_build_root;
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::EnsureOutcome;
use crate::folder::{index_folder, release_writer_lock_in};
use crate::registry::{project_layer_of, ProjectKind};
use crate::JobKind;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::store::location::database_path_in;

const RECHECK: Duration = Duration::from_secs(1);

pub(super) fn rehold_root(shared: &ServiceShared, root: &Path, folder: Option<&str>) -> Result<(), String> {
    let key = HoldKey::of(root, folder);
    let folder = key.folder.as_deref();
    let overlay = project_layer_of(&shared.options.state_dir, root).is_some_and(|l| l.kind == ProjectKind::Overlay);
    let no_seed = (shared.options.env)("CCTING_NO_AUTO_SEED").as_deref() == Some("1");
    if (!overlay || no_seed) && !database_path_in(root, index_folder(folder).as_deref()).is_file() {
        let building =
            matches!(cold_build_dropped_root(shared, root, key.clone(), no_seed), EnsureOutcome::Building { .. });
        let queued = building && cold_build_queued(&shared.lock(), &key);
        release_writer_lock_in(root, folder, WRITER_LOCK_FILE);
        if !queued {
            release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
            leave_building(shared, &key);
        }
        return Ok(());
    }
    let result = reopen(shared, &key);
    release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
    leave_building(shared, &key);
    result
}

fn reopen(shared: &ServiceShared, key: &HoldKey) -> Result<(), String> {
    let mut state = shared.lock();
    let generation = state.next_generation;
    state.next_generation += 1;
    if let Err(e) = state.queue.enqueue(JobKind::Open, &key.root, key.folder.as_deref(), &[]) {
        shared.log(&format!("could not queue the open of {}: {e}", key.root));
        return Err(e.to_string());
    }
    state.holds.insert(key.clone(), Hold::opening(generation));
    shared.notify();
    loop {
        match state.holds.get(key).filter(|h| h.generation == generation).map(|h| &h.phase) {
            Some(HoldPhase::Opening) if !state.stopping => state = shared.wait(state, RECHECK),
            Some(HoldPhase::Failed(message)) => return Err(message.clone()),
            _ => return Ok(()),
        }
    }
}

/// Whether the cold build of `key` owns `building`: a `ColdBuild` job of `key`'s root and folder waits or runs, or
/// `key` has already left `building`, which only that job's end does while this caller holds it.
fn cold_build_queued(state: &ServiceState, key: &HoldKey) -> bool {
    !state.building.contains(key)
        || state
            .queue
            .find_queued(|job| job.kind == JobKind::ColdBuild && job.root == key.root && job.folder == key.folder)
            .is_some()
}

/// Takes `key` out of `building` under the service lock, then announces it with the lock dropped.
fn leave_building(shared: &ServiceShared, key: &HoldKey) {
    shared.lock().building.remove(key);
    shared.notify();
}

/// The cold build of `root` (its key `key`) with no index file, an index layer or (only with `no_seed`) an overlay
/// layer, while the caller holds `key` in `building`: with `no_seed` (`CCTING_NO_AUTO_SEED` set to `1` in the
/// service's `env`) nothing is built and it answers `none`, and like `ensure_root` it never holds an indexed ancestor
/// (`rehold_root` then frees both pid files and takes the root out of `building`, unheld); else `cold_build_root` for
/// the root's own key, never an indexed ancestor's. No seed: the root has a layer file, so a copy from a sibling never
/// applies.
fn cold_build_dropped_root(shared: &ServiceShared, root: &Path, key: HoldKey, no_seed: bool) -> EnsureOutcome {
    if no_seed {
        return EnsureOutcome::NoIndex { worktree: None, unbuilt: None };
    }
    cold_build_root(shared, root, key, false, true)
}
