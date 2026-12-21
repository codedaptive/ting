use std::path::Path;

use super::catch_up_pin::catch_up_pin;
use super::finish_job::finish_job;
use super::hold_key::HoldKey;
use super::job_start::JobStart;
use super::push_queue_places::push_queue_places;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::state_guard::StateGuard;
use super::JobEvent;
use crate::{JobKind, QueuedJob};
use ::watch_sync::WatchSyncError;

pub(super) fn drop_gone_job<'a>(
    shared: &'a ServiceShared,
    state: StateGuard<'a>,
    job: &QueuedJob,
) -> (StateGuard<'a>, bool) {
    if !job.kind.needs_root() || Path::new(&job.root).is_dir() {
        return (state, false);
    }
    drop(state);
    push_queue_places(shared);
    let message = format!("{} is gone", job.root);
    shared.job_line(&JobEvent::End {
        kind: job.kind,
        root: job.root.clone(),
        error: Some(message.clone()),
    });
    let catch_up_over = (job.kind == JobKind::CatchUp).then(|| catch_up_pin(&shared.options.state_dir, job));
    let key = HoldKey { root: job.root.clone(), folder: job.folder.clone() };
    let mut state = shared.lock();
    if let (Some(pin), Some(hold)) = (catch_up_over, state.holds.get_mut(&key)) {
        hold.catch_up_over = pin;
    }
    if matches!(job.kind, JobKind::ColdBuild | JobKind::Seed) {
        clear_build_claims(&mut state, &key, job);
    }
    state.base_moving.remove(&key);
    let notes = finish_job(&mut state, job, Err(WatchSyncError::Failed(message)), None);
    shared.notify();
    drop(state);
    notes.iter().for_each(|line| shared.log(line));
    (shared.lock(), true)
}

fn clear_build_claims(state: &mut ServiceState, key: &HoldKey, job: &QueuedJob) {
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
