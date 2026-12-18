use std::path::Path;

use super::close_held_root::take_locks;
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::discard_marked::discard_marked;
use super::retire::retire;
use super::service_shared::ServiceShared;
use crate::folder::release_writer_lock_in;
use ::host_lock::writer::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};

pub(super) fn discard_cancelled(shared: &ServiceShared, key: &HoldKey) {
    let root = &key.root;
    let path = Path::new(root);
    let dir = &shared.options.state_dir;
    let folder = key.folder.as_deref();
    let held_generation = |state: &super::service_state::ServiceState| {
        state.holds.get(key).filter(|hold| hold.owner && !hold.closed).map(|hold| hold.generation)
    };
    let held = held_generation(&shared.lock());
    if !take_locks(path, folder, held.is_some()) {
        return;
    }
    let mut state = shared.lock();
    if held_generation(&state) != held {
        drop(state);
        if held.is_none() {
            release_writer_lock_in(path, folder, WRITER_LOCK_FILE);
        }
        release_writer_lock_in(path, folder, REBUILD_LOCK_FILE);
        return;
    }
    let old = if held.is_some() {
        let generation = state.next_generation;
        state.next_generation += 1;
        state.holds.insert(key.clone(), Hold::opening(generation))
    } else {
        None
    };
    drop(state);
    if old.is_none_or(|hold| retire(shared, key, hold)) {
        if let Err(error) = discard_marked(dir, path, folder) {
            shared.log(&format!("could not drop the index of {root}: {error}"));
        }
    }
    release_writer_lock_in(path, folder, WRITER_LOCK_FILE);
    release_writer_lock_in(path, folder, REBUILD_LOCK_FILE);
}
