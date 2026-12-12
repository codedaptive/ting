use std::path::Path;

use super::hold_key::HoldKey;
use super::queued_job::queued_job;
use super::service_shared::ServiceShared;
use super::QueuePlace;
use ::shared::git::canonical_path;

pub(super) fn queue_place_of(shared: &ServiceShared, root: &str, folder: Option<&str>) -> QueuePlace {
    let key = HoldKey::of(&canonical_path(Path::new(root)), folder);
    let state = shared.lock();
    if state.rebuild_keys.contains(&key) {
        return QueuePlace::NotQueued;
    }
    let Some(id) = queued_job(&state, &key) else { return QueuePlace::NotQueued };
    match state.queue.jobs_ahead(&id) {
        Some(jobs_ahead) => QueuePlace::Queued { jobs_ahead },
        None => QueuePlace::Running,
    }
}
