use std::path::Path;
use std::sync::MutexGuard;
use std::time::Duration;

use super::hold_key::HoldKey;
use super::layer_finished::layer_finished;
use super::opens_hold::opens_hold;
use super::queue_open::queue_open;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use crate::registry::{project_layer_of, ProjectKind};
use ::watch_sync::WatchSyncError;

const RECHECK: Duration = Duration::from_secs(1);

pub(super) fn wait_for_opening<'a>(
    shared: &'a ServiceShared,
    mut state: MutexGuard<'a, ServiceState>,
    key: &HoldKey,
    checked_generation: &mut Option<u64>,
    remaining: Option<Duration>,
) -> Result<MutexGuard<'a, ServiceState>, WatchSyncError> {
    let not_held = || WatchSyncError::NotHeld(format!("{} is not held by the index builder", key.root));
    if state.queue.find_queued(|job| opens_hold(job, key) && !state.cancelled(&job.id)).is_none() {
        queue_open(&mut state, key).map_err(WatchSyncError::Failed)?;
        shared.notify();
        return Err(not_held());
    }
    if remaining == Some(Duration::ZERO) {
        return Ok(state);
    }
    let generation = state.holds[key].generation;
    if *checked_generation == Some(generation) {
        return Ok(shared.wait(state, remaining.map_or(RECHECK, |left| left.min(RECHECK))));
    }
    drop(state);
    let dir = &shared.options.state_dir;
    let path = Path::new(&key.root);
    if project_layer_of(dir, path).is_some_and(|layer| layer.kind == ProjectKind::Overlay)
        && !layer_finished(dir, path, key.folder.as_deref())
    {
        return Err(not_held());
    }
    *checked_generation = Some(generation);
    Ok(shared.lock())
}
