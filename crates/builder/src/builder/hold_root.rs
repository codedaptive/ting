use std::path::Path;
use std::time::Instant;

use super::hold_phase::HoldPhase;
use super::hold_key::HoldKey;
use super::hold_result::HoldResult;
use super::queue_open::queue_open;
use super::service_shared::ServiceShared;
use crate::folder::is_rebuild_in_progress_in;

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
                let generation = match queue_open(shared, &mut state, &key) {
                    Ok(generation) => generation,
                    Err(error) => return HoldResult::Failed(error),
                };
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
