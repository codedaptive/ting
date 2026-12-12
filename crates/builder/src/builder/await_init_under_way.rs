use std::path::Path;

use super::await_work_under_way::await_work_under_way;
use super::detach_progress_request::detach_progress_request;
use super::hold_key::HoldKey;
use super::queued_job::queued_job;
use super::root_initialized::root_initialized;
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
    let attached = attach_to_explicit_build(shared, &key, request);
    let detach = |state: &mut ServiceState| {
        if let Some(job) = &attached {
            detach_progress_request(state, job, request);
        }
    };
    let failure = match await_work_under_way(shared, shared.lock(), &key) {
        UnderWayEnd::JobEnded { mut state, id, outcome } => {
            detach(&mut state);
            if !state.waiters.contains_key(&id) {
                state.builds.remove(&id);
            }
            outcome.err().map(|e| e.message().to_string())
        }
        UnderWayEnd::NothingQueued => {
            detach(&mut shared.lock());
            None
        }
        UnderWayEnd::Stopping => {
            detach(&mut shared.lock());
            return Err(WatchSyncError::Failed("the index builder is stopping".into()));
        }
    };
    if root_initialized(root, &key) {
        return Ok(InitAnswer::AlreadyInitialized { root: key.root });
    }
    Err(WatchSyncError::Failed(failure.unwrap_or_else(|| "the build under way ended with no index".into())))
}

fn attach_to_explicit_build(shared: &ServiceShared, key: &HoldKey, request: u64) -> Option<String> {
    let mut state = shared.lock();
    let id = queued_job(&state, key)?;
    state.progress_requests.get_mut(&id)?.push(request);
    if !state.rebuild_keys.contains(key) {
        if let Some(ahead) = state.queue.jobs_ahead(&id) {
            shared.send_places_after_unlock(state, vec![(request, ahead)]);
        }
    }
    Some(id)
}
