use std::path::Path;

use crate::folder::release_writer_lock_in;
use super::retire::retire;
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::layer_finished::layer_finished;
use super::queue_unheld_open::queue_unheld_open;
use super::service_shared::ServiceShared;
use ::host_lock::writer::WRITER_LOCK_FILE;
use crate::JobKind;

pub(super) fn begin_open(shared: &ServiceShared, key: &HoldKey, overlay: bool) -> Option<u64> {
    let (generation, retired) = prepare_open(shared, key, overlay)?;
    if let Some(old) = retired {
        let owner = old.owner;
        retire(shared, key, old);
        if owner {
            release_writer_lock_in(Path::new(&key.root), key.folder.as_deref(), WRITER_LOCK_FILE);
        }
    }
    Some(generation)
}

fn prepare_open(shared: &ServiceShared, key: &HoldKey, overlay: bool) -> Option<(u64, Option<Hold>)> {
    let mut state = shared.lock();
    let Some(hold) = state.holds.get(key) else {
        drop(state);
        if overlay {
            queue_unfinished_layer(shared, key);
        }
        return None;
    };
    if hold.closed {
        return None;
    }
    let mut generation = hold.generation;
    let mut retired = None;
    if hold.phase != HoldPhase::Opening {
        if !overlay {
            return None;
        }
        if !state.layer_builds_owed.contains(key) {
            if matches!(hold.phase, HoldPhase::Failed(_)) {
                queue_unheld_open(shared, state, key, " again: its last open failed");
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
    Some((generation, retired))
}

fn queue_unfinished_layer(shared: &ServiceShared, key: &HoldKey) {
    if layer_finished(&shared.options.state_dir, Path::new(&key.root), key.folder.as_deref()) {
        return;
    }
    let state = shared.lock();
    if !state.holds.contains_key(key) {
        queue_unheld_open(shared, state, key, ": its open found no hold to open");
    }
}
