use std::path::Path;

use super::catch_up_pin::catch_up_pin;
use super::clear_build_claims::clear_build_claims;
use super::fail_open_in::fail_open_in;
use super::finish_job::finish_job;
use super::hold_key::HoldKey;
use super::push_queue_places::push_queue_places;
use super::service_shared::ServiceShared;
use super::state_guard::StateGuard;
use super::JobEvent;
use crate::folder::is_absent;
use crate::registry::{project_layer_of, ProjectKind};
use crate::{JobKind, QueuedJob};
use ::watch_sync::WatchSyncError;

pub(super) fn drop_gone_job<'a>(
    shared: &'a ServiceShared,
    state: StateGuard<'a>,
    job: &QueuedJob,
) -> (StateGuard<'a>, bool) {
    if !job.kind.needs_root() || !is_absent(Path::new(&job.root)) {
        return (state, false);
    }
    let key = HoldKey { root: job.root.clone(), folder: job.folder.clone() };
    let generation = state.holds.get(&key).map(|hold| hold.generation);
    drop(state);
    push_queue_places(shared);
    let message = format!("{} is gone", job.root);
    shared.job_line(&JobEvent::End {
        kind: job.kind,
        root: job.root.clone(),
        error: Some(message.clone()),
    });
    let catch_up_over = (job.kind == JobKind::CatchUp).then(|| catch_up_pin(&shared.options.state_dir, job));
    let overlay_open = job.kind == JobKind::Open
        && project_layer_of(&shared.options.state_dir, Path::new(&job.root))
            .is_some_and(|layer| layer.kind == ProjectKind::Overlay);
    let mut state = shared.lock();
    if overlay_open {
        fail_open_in(&mut state, &key, generation, true, &message);
    }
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
