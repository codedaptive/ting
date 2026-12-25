use std::path::Path;

use super::await_registered_job::await_registered_job;
use super::await_work_under_way::await_work_under_way;
use super::detach_progress_request::detach_progress_request;
use super::hold_key::HoldKey;
use super::own_layer_built::own_layer_built;
use super::queue_places_due::queue_places_due;
use super::queued_job::queued_job;
use super::root_initialized::root_initialized;
use super::send_places_after_unlock::send_places_after_unlock;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::under_way_end::UnderWayEnd;
use super::InitAnswer;
use ::watch_sync::WatchSyncError;

pub(super) fn await_init_under_way(
    shared: &ServiceShared,
    root: &Path,
    key: HoldKey,
    request: u64,
) -> Result<InitAnswer, WatchSyncError> {
    let mut state = shared.lock();
    let end = if let Some(id) = queued_job(&state, &key) {
        *state.waiters.entry(id.clone()).or_default() += 1;
        let due = attach_to_explicit_build(&mut state, &id, request);
        send_places_after_unlock(shared, state, due);
        let (state, outcome) = await_registered_job(shared, shared.lock(), &id, None, &|_| None);
        UnderWayEnd::JobEnded { state, id, outcome }
    } else {
        await_work_under_way(shared, state, &key)
    };
    let failure = match end {
        UnderWayEnd::JobEnded { mut state, id, outcome } => {
            detach_progress_request(&mut state, &id, request);
            state.take_build(&id);
            match outcome {
                Err(error @ WatchSyncError::NotHeld(_)) => return Err(error),
                other => other.err().map(|e| e.message().to_string()),
            }
        }
        UnderWayEnd::NothingQueued => None,
        UnderWayEnd::Stopping => {
            return Err(WatchSyncError::Failed("the index builder is stopping".into()));
        }
    };
    if root_initialized(root, &key) || own_layer_built(shared, root, key.folder.as_deref()) {
        return Ok(InitAnswer::AlreadyInitialized { root: key.root });
    }
    Err(WatchSyncError::Failed(failure.unwrap_or_else(|| "the build under way ended with no index".into())))
}

fn attach_to_explicit_build(state: &mut ServiceState, id: &str, request: u64) -> Vec<(u64, u32)> {
    let Some(requests) = state.progress_requests.get_mut(id) else { return Vec::new() };
    requests.push(request);
    let Some(ahead) = state.queue.jobs_ahead(id) else { return Vec::new() };
    if state.queue_places.get(id) == Some(&ahead) {
        return vec![(request, ahead)];
    }
    queue_places_due(state)
}
