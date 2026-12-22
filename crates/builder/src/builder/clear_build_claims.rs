use super::hold_key::HoldKey;
use super::job_start::JobStart;
use super::service_state::ServiceState;
use crate::{JobKind, QueuedJob};

pub(super) fn clear_build_claims(state: &mut ServiceState, key: &HoldKey, job: &QueuedJob) {
    let id = &job.id;
    state.plain_cold_builds.remove(key);
    state.explicit_builds.remove(key);
    let handed = matches!(state.job_starts.get(id), Some(JobStart::Handed(_)));
    if !handed && (job.kind == JobKind::Seed || !state.progress_requests.contains_key(id)) {
        state.building.remove(key);
    }
    state.failed_builds.remove(key);
    state.seed_fallbacks.remove(id);
    state.rebuild_jobs.remove(id);
    if !handed {
        state.job_starts.remove(id);
    }
}
