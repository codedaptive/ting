//! `rehold_root`: open a root again after `close_held_root`, and let go of what that took.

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

/// How long a wait sleeps between rechecks when nothing is announced (every change is announced).
const RECHECK: Duration = Duration::from_secs(1);

pub(super) fn rehold_root(shared: &ServiceShared, root: &Path, folder: Option<&str>) {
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
        return;
    }
    let mut state = shared.lock();
    let generation = state.next_generation;
    state.next_generation += 1;
    match state.queue.enqueue(JobKind::Open, &key.root, folder, &[]) {
        Ok(_) => {
            let hold = Hold { open: state.open_intents.remove(&key), ..Hold::opening(generation) };
            state.holds.insert(key.clone(), hold);
            shared.notify();
            while !state.stopping
                && state.holds.get(&key).is_some_and(|h| h.generation == generation && h.phase == HoldPhase::Opening)
            {
                state = shared.wait(state, RECHECK);
            }
        }
        Err(e) => shared.log(&format!("could not queue the open of {}: {e}", key.root)),
    }
    drop(state);
    release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
    leave_building(shared, &key);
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
