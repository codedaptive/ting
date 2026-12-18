use std::path::Path;

use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::rehold_root::rehold_root;
use super::release_hold::release_hold;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use crate::folder::{read_writer_lock_in, release_writer_lock_in, try_acquire_writer_lock_in};
use ::host_lock::writer::WriterAcquire;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::host_lock::writer::WRITER_LOCK_FILE;

/// The writer-lock mode of the `rebuild.pid` this call takes.
const REGISTER_LOCK_MODE: &str = "register";

pub(super) fn close_held_root(shared: &ServiceShared, root: &Path, folder: Option<&str>) -> Result<(), String> {
    let key = HoldKey::of(root, folder);
    let folder = key.folder.as_deref();
    let in_use = |detail: &str| format!("the index of {} is in use{detail}", key.root);
    let mut answer = hold_root(shared, root, folder);
    while answer == HoldResult::Opening && !shared.lock().stopping {
        answer = hold_root(shared, root, folder);
    }
    if let HoldResult::Failed(message) = answer {
        return Err(in_use(&format!(": {message}")));
    }
    if !own_hold(&shared.lock(), &key) {
        return Err(in_use(""));
    }
    let rebuild = try_acquire_writer_lock_in(root, folder, REGISTER_LOCK_MODE, REBUILD_LOCK_FILE);
    if !matches!(rebuild, Ok(WriterAcquire::Acquired { .. })) {
        return Err(in_use(""));
    }
    {
        let mut state = shared.lock();
        if !own_hold(&state, &key) {
            drop(state);
            release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
            return Err(in_use(""));
        }
        state.building.insert(key.clone());
    }
    shared.notify();
    let writer_ours = || read_writer_lock_in(root, folder, WRITER_LOCK_FILE).is_some_and(|w| w.pid == std::process::id());
    if !release_hold(shared, &key, false) || !writer_ours() {
        let _ = rehold_root(shared, root, folder);
        return Err(in_use(""));
    }
    Ok(())
}

/// Whether the hold of `key` is this process's to write and not being released, with the service not stopping.
fn own_hold(state: &ServiceState, key: &HoldKey) -> bool {
    !state.stopping
        && state.holds.get(key).is_some_and(|hold| hold.phase == HoldPhase::Held && hold.owner && !hold.closed)
}
