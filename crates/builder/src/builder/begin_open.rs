use std::path::Path;

use crate::folder::release_writer_lock_in;
use super::retire::retire;
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::service_shared::ServiceShared;
use ::host_lock::writer::WRITER_LOCK_FILE;
use crate::JobKind;

pub(super) fn begin_open(shared: &ServiceShared, key: &HoldKey, overlay: bool) -> Option<u64> {
    let mut state = shared.lock();
    let hold = state.holds.get(key).filter(|hold| !hold.closed)?;
    let mut generation = hold.generation;
    let mut retired = None;
    if hold.phase != HoldPhase::Opening {
        if !overlay {
            return None;
        }
        if !state.layer_builds_owed.contains(key) {
            if matches!(hold.phase, HoldPhase::Failed(_)) {
                let result = super::request_layer_build::request_layer_build(&mut state, key);
                drop(state);
                shared.notify();
                let root = &key.root;
                shared.log(&match result {
                    Ok(()) => format!("queued the layer build of {root} again: its last open failed"),
                    Err(error) => format!("could not queue the open of {root}: {error}"),
                });
            }
            return None;
        }
        generation = state.next_generation;
        state.next_generation += 1;
        retired = state.holds.insert(key.clone(), Hold::opening(generation));
    }
    if overlay {
        let next = state.queue.find_waiting(|job| {
            job.kind == JobKind::Open && job.root == key.root && job.folder == key.folder
        });
        if next.is_none() {
            state.layer_builds_owed.remove(key);
        }
        state.layer_failures.remove(key);
    }
    drop(state);
    if let Some(old) = retired {
        let owner = old.owner;
        retire(shared, key, old);
        if owner {
            release_writer_lock_in(Path::new(&key.root), key.folder.as_deref(), WRITER_LOCK_FILE);
        }
    }
    Some(generation)
}
