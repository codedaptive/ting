use std::sync::MutexGuard;

use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::EnsureOutcome;
use crate::JobKind;

pub(super) fn queue_cold_build(
    shared: &ServiceShared,
    mut state: MutexGuard<'_, ServiceState>,
    key: HoldKey,
    plain: bool,
    held: bool,
) -> EnsureOutcome {
    if !held && state.building.contains(&key) {
        return EnsureOutcome::Building { root: key.root };
    }
    match state.queue.enqueue(JobKind::ColdBuild, &key.root, key.folder.as_deref(), &[]) {
        Ok(_) => {
            if plain {
                state.plain_cold_builds.insert(key.clone());
            }
            state.building.insert(key.clone());
            shared.notify();
            EnsureOutcome::Building { root: key.root }
        }
        Err(e) => {
            drop(state);
            shared.log(&format!("could not queue the cold build of {}: {e}", key.root));
            EnsureOutcome::NoIndex { worktree: None, unbuilt: None }
        }
    }
}
