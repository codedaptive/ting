use std::path::Path;
use std::time::Instant;

use super::hold_phase::HoldPhase;
use super::hold_key::HoldKey;
use super::hold_result::HoldResult;
use super::queue_open::queue_open;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::state_guard::StateGuard;
use crate::folder::is_rebuild_in_progress_in;
use crate::registry::{project_layer_of, ProjectKind};

pub(super) fn hold_root(shared: &ServiceShared, root: &Path, folder: Option<&str>) -> HoldResult {
    let key = HoldKey::of(root, folder);
    let path = Path::new(&key.root);
    let dir = &shared.options.state_dir;
    let overlay = project_layer_of(dir, path).is_some_and(|layer| layer.kind == ProjectKind::Overlay);
    let deadline = Instant::now() + shared.options.timing.open_wait;
    let mut state = shared.lock();
    let generation = loop {
        match state.holds.get(&key) {
            Some(hold) if hold.closed && overlay => return HoldResult::Opening,
            Some(hold) if hold.closed => {}
            Some(hold) if !overlay && hold.waiters == 0 && matches!(hold.phase, HoldPhase::Failed(_)) => {
                state.holds.remove(&key);
                continue;
            }
            Some(hold) => break hold.generation,
            None => {
                if rebuilding(&state, &key) {
                    return HoldResult::Rebuilding;
                }
                let generation = match queue_open(&mut state, &key) {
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
    await_open(shared, state, &key, generation, (!overlay).then_some(deadline))
}

fn await_open<'a>(
    shared: &'a ServiceShared,
    mut state: StateGuard<'a>,
    key: &HoldKey,
    generation: u64,
    deadline: Option<Instant>,
) -> HoldResult {
    if let Some(hold) = state.hold_mut(key, generation) {
        hold.waiters += 1;
    }
    let result = loop {
        let hold = state.holds.get(key).filter(|hold| hold.generation == generation);
        match hold.map(|hold| (&hold.phase, hold.closed)) {
            Some((HoldPhase::Opening, _)) => {}
            Some((HoldPhase::Failed(error), _)) => break HoldResult::Failed(error.clone()),
            Some((HoldPhase::Held | HoldPhase::Foreign { .. }, false)) => break HoldResult::Held,
            None | Some((_, true)) if rebuilding(&state, key) => break HoldResult::Rebuilding,
            None | Some((_, true)) => break HoldResult::Opening,
        }
        let Some(deadline) = deadline else { break HoldResult::Opening };
        let now = Instant::now();
        if now >= deadline || state.stopping {
            break HoldResult::Opening;
        }
        state = shared.wait(state, deadline - now);
    };
    if let Some(hold) = state.hold_mut(key, generation) {
        hold.waiters -= 1;
    }
    result
}

fn rebuilding(state: &ServiceState, key: &HoldKey) -> bool {
    is_rebuild_in_progress_in(Path::new(&key.root), key.folder.as_deref()) || state.building.contains(key)
}
