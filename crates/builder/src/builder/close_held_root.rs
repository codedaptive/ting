use std::path::Path;

use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::rehold_root::rehold_root;
use super::release_end::ReleaseEnd;
use super::release_hold::release_hold;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use crate::folder::{read_writer_lock_in, release_writer_lock_in, try_acquire_writer_lock_in};
use crate::JobKind;
use ::host_lock::writer::WriterAcquire;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::host_lock::writer::WRITER_LOCK_FILE;

const REGISTER_LOCK_MODE: &str = "register";

pub(super) fn close_held_root(shared: &ServiceShared, root: &Path, folder: Option<&str>) -> Result<(), String> {
    let key = HoldKey::of(root, folder);
    let folder = key.folder.as_deref();
    let in_use = || format!("the index of {} is in use", key.root);
    let mut state = shared.lock();
    while opening_here(&state, &key) {
        state = shared.wait_for_change(state);
    }
    let held = writer_held(&mut state, &key).ok_or_else(in_use)?;
    if !take_locks(root, folder, held) {
        return Err(in_use());
    }
    state.building.insert(key.clone());
    drop(state);
    shared.notify();
    if !held {
        return Ok(());
    }
    let writer_ours = || read_writer_lock_in(root, folder, WRITER_LOCK_FILE).is_some_and(|w| w.pid == std::process::id());
    let closed = matches!(release_hold(shared, &key, false), ReleaseEnd::Closed | ReleaseEnd::CloseFailed(_));
    if !closed || !writer_ours() {
        rehold_root(shared, root, folder);
        return Err(in_use());
    }
    Ok(())
}

fn writer_held(state: &mut ServiceState, key: &HoldKey) -> Option<bool> {
    if state.stopping || state.building.contains(key) {
        return None;
    }
    match state.holds.get(key) {
        None => Some(false),
        Some(hold) if matches!(hold.phase, HoldPhase::Failed(_)) => {
            state.holds.remove(key);
            Some(false)
        }
        Some(hold) if hold.phase == HoldPhase::Held && hold.owner && !hold.closed => Some(true),
        _ => None,
    }
}

fn opening_here(state: &ServiceState, key: &HoldKey) -> bool {
    !state.stopping
        && state.holds.get(key).is_some_and(|hold| hold.phase == HoldPhase::Opening)
        && state.queue.state().running.iter().any(|job| {
            job.kind == JobKind::Open && job.root == key.root && job.folder == key.folder
        })
}

pub(super) fn take_locks(root: &Path, folder: Option<&str>, held: bool) -> bool {
    let acquire = |file| matches!(
        try_acquire_writer_lock_in(root, folder, REGISTER_LOCK_MODE, file),
        Ok(WriterAcquire::Acquired { .. })
    );
    if !acquire(REBUILD_LOCK_FILE) {
        return false;
    }
    if held || acquire(WRITER_LOCK_FILE) {
        return true;
    }
    release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
    false
}
