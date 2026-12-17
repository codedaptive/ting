use crate::cold_build_root::cold_build_root;
use builder_folder::{index_folder, release_writer_lock_in};
use builder_holds::{Hold, HoldKey, HoldPhase, ServiceShared, ServiceState};
use builder_protocol::EnsureOutcome;
use builder_queue::JobKind;
use builder_registry::project_layer_of;
use index_data::ProjectKind;
use host_lock_rebuild::REBUILD_LOCK_FILE;
use host_lock_writer::WRITER_LOCK_FILE;
use std::path::Path;
use std::time::Duration;
use store_location::database_path_in;

/// How long a wait sleeps between rechecks when nothing is announced (every change is announced).
const RECHECK: Duration = Duration::from_secs(1);

/// Opens `root`'s index in `folder` (None: the default folder; its key, lock files, index and cold build are that
/// folder's) again after `close_held_root`, which left it in `building` with `writer.pid` and `rebuild.pid` this
/// process's. Every let-go here frees the pid files it gives up first, with no service lock held, and only then takes
/// the lock to take the root out of `building` and announce it, so no caller sees the root out of `building` while
/// this process's `rebuild.pid` stands.
///
/// A root with no index file that is an index layer, or an overlay layer while `CCTING_NO_AUTO_SEED` is `1` in the
/// service's `env` (read once, with no service lock held), keeps `building` and `writer.pid` while
/// `cold_build_dropped_root` runs, so no hold of it can start in between. When that answers `building` and, under the
/// lock, a cold build of the root is waiting or running, only `writer.pid` is freed: that job owns `building` and
/// `rebuild.pid` (it takes `rebuild.pid` on this process's own record, and frees it when it ends, built or refused at
/// admission, except a refusal of a root that now resolves elsewhere, which frees none). When the root has already
/// left `building`, the job has ended and freed both (bar that case), so only `writer.pid` is left to free.
/// Otherwise (always, with seeding off: nothing is queued) `writer.pid` and `rebuild.pid` are freed and the root
/// leaves `building`, unheld.
///
/// A root with an index file, or an overlay layer with no index file while seeding is on (an overlay is built by its
/// open, never cold-built), gets a new hold whose `open` job is queued while the root stays in `building` (no other
/// hold of it can start meanwhile; `hold_root` would refuse it), waited for with no deadline until it leaves
/// `Opening`, goes away, or the service stops. A failed queue of the open is logged. Then `rebuild.pid` is freed and
/// the root leaves `building`.
pub fn rehold_root(shared: &ServiceShared, root: &Path, folder: Option<&str>) {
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
            state.holds.insert(key.clone(), Hold::opening(generation));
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
