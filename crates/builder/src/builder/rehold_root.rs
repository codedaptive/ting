use std::path::Path;

use super::cold_build_root::cold_build_root;
use super::hold_key::HoldKey;
use super::queue_open::queue_open;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::EnsureOutcome;
use crate::folder::{index_folder, release_writer_lock_in};
use crate::registry::own_layer_folder;
use crate::JobKind;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::shared::git::default_vcs;
use ::store::location::database_path_in;

pub(super) fn rehold_root(shared: &ServiceShared, root: &Path, folder: Option<&str>) {
    let key = HoldKey::of(root, folder);
    let folder = key.folder.as_deref();
    let layered = own_layer_folder(&default_vcs(), root);
    let no_seed = (shared.options.env)("CCTING_NO_AUTO_SEED").as_deref() == Some("1");
    if !layered && !database_path_in(root, index_folder(folder).as_deref()).is_file() {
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
    {
        let mut state = shared.lock();
        if let Err(error) = queue_open(&mut state, &key) {
            shared.log(&format!("could not queue the open of {}: {error}", key.root));
        }
        shared.notify();
    }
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

fn cold_build_dropped_root(shared: &ServiceShared, root: &Path, key: HoldKey, no_seed: bool) -> EnsureOutcome {
    if no_seed {
        return EnsureOutcome::NoIndex { worktree: None, unbuilt: None };
    }
    cold_build_root(shared, root, key, false, true)
}
