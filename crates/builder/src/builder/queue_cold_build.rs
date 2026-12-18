use std::sync::MutexGuard;

use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::EnsureOutcome;
use crate::JobKind;
use ::watch_sync::WatchSyncError;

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
    match enqueue_cold_build(&mut state, &key, plain) {
        Ok(_) => {
            shared.notify();
            EnsureOutcome::Building { root: key.root }
        }
        Err(e) => {
            drop(state);
            shared.log(e.message());
            EnsureOutcome::NoIndex { worktree: None, unbuilt: None }
        }
    }
}

pub(super) fn enqueue_cold_build(
    state: &mut ServiceState,
    key: &HoldKey,
    plain: bool,
) -> Result<String, WatchSyncError> {
    let id = state.queue.enqueue(JobKind::ColdBuild, &key.root, key.folder.as_deref(), &[])
        .map_err(|e| WatchSyncError::Failed(format!("could not queue the cold build of {}: {e}", key.root)))?;
    if plain {
        state.plain_cold_builds.insert(key.clone());
    }
    state.building.insert(key.clone());
    Ok(id)
}
