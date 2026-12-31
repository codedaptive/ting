use super::hold_key::HoldKey;
use super::job_start::JobStart;
use super::service_state::ServiceState;
use ::watch_sync::WatchSyncError;

pub(super) fn finish_build(
    state: &mut ServiceState,
    id: &str,
    key: HoldKey,
    explicit: bool,
    outcome: Result<Result<Option<JobStart>, WatchSyncError>, String>,
) -> Result<(), WatchSyncError> {
    if matches!(outcome, Ok(Err(WatchSyncError::Failed(_) | WatchSyncError::NotHeld(_)))) {
        state.failed_builds.insert(key.clone());
    }
    let result = outcome.unwrap_or_else(|refusal| Err(WatchSyncError::Failed(refusal)));
    if JobStart::releases_claim(explicit, result.as_ref().ok().and_then(Option::as_ref)) {
        state.building.remove(&key);
    }
    if let Some(start) = result?.filter(|_| explicit && state.waiters.contains_key(id)) {
        record_start(state, id, key, start);
    }
    Ok(())
}

fn record_start(state: &mut ServiceState, id: &str, key: HoldKey, start: JobStart) {
    if let JobStart::Handed(next) = &start {
        state.explicit_builds.insert(key);
        *state.waiters.entry(next.clone()).or_default() += 1;
        if let Some(requests) = state.progress_requests.remove(id) {
            state.progress_requests.insert(next.clone(), requests);
        }
    }
    state.job_starts.insert(id.to_owned(), start);
}
