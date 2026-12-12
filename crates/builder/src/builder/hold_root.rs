use std::path::Path;
use std::time::Instant;

use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::hold_result::HoldResult;
use super::opening_hold::opening_hold;
use super::service_shared::ServiceShared;
use crate::folder::is_rebuild_in_progress_in;
use crate::JobKind;

pub(super) fn hold_root(shared: &ServiceShared, root: &Path, folder: Option<&str>) -> HoldResult {
    let key = HoldKey::of(root, folder);
    let deadline = Instant::now() + shared.options.timing.open_wait;
    let mut state = shared.lock();
    let generation = loop {
        match state.holds.get(&key) {
            Some(hold) if hold.closed => {}
            Some(hold) if matches!(hold.phase, HoldPhase::Failed(_)) => {
                state.holds.remove(&key);
                continue;
            }
            Some(hold) => break hold.generation,
            None => {
                if is_rebuild_in_progress_in(root, key.folder.as_deref()) || state.building.contains(&key) {
                    return HoldResult::Rebuilding;
                }
                let generation = state.next_generation;
                state.next_generation += 1;
                if let Err(e) = state.queue.enqueue(JobKind::Open, &key.root, key.folder.as_deref(), &[]) {
                    state.open_intents.remove(&key);
                    return HoldResult::Failed(e.to_string());
                }
                let hold = opening_hold(&mut state, &key, generation);
                state.holds.insert(key.clone(), hold);
                shared.notify();
                break generation;
            }
        }
        let now = Instant::now();
        if now >= deadline || state.stopping {
            return HoldResult::Opening;
        }
        state = shared.wait(state, deadline - now);
    };
    loop {
        match state.holds.get(&key).filter(|hold| hold.generation == generation).map(|hold| &hold.phase) {
            None => return HoldResult::Held,
            Some(HoldPhase::Opening) => {}
            Some(HoldPhase::Failed(error)) => return HoldResult::Failed(error.clone()),
            Some(HoldPhase::Held | HoldPhase::Foreign { .. }) => return HoldResult::Held,
        }
        let now = Instant::now();
        if now >= deadline || state.stopping {
            return HoldResult::Opening;
        }
        state = shared.wait(state, deadline - now);
    }
}
