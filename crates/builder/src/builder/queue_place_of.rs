use std::path::Path;

use super::hold_key::HoldKey;
use super::queued_job::queued_job;
use super::service_shared::ServiceShared;
use super::QueuePlace;
use crate::registry::{project_layer_of, ProjectKind};
use crate::JobKind;
use ::shared::git::canonical_path;

pub(super) fn queue_place_of(shared: &ServiceShared, root: &str, folder: Option<&str>) -> QueuePlace {
    let key = HoldKey::of(&canonical_path(Path::new(root)), folder);
    let overlay = project_layer_of(&shared.options.state_dir, Path::new(&key.root))
        .is_some_and(|layer| layer.kind == ProjectKind::Overlay);
    let state = shared.lock();
    if overlay {
        let open = state.queue.find_waiting(|job| {
            job.kind == JobKind::Open && job.root == key.root && job.folder == key.folder
        });
        if let Some(jobs_ahead) = open.and_then(|job| state.queue.jobs_ahead(&job.id)) {
            return QueuePlace::Queued { jobs_ahead };
        }
    }
    if state.rebuild_keys.contains(&key) {
        return QueuePlace::NotQueued;
    }
    let Some(id) = queued_job(&state, &key) else { return QueuePlace::NotQueued };
    match state.queue.jobs_ahead(&id) {
        Some(jobs_ahead) => QueuePlace::Queued { jobs_ahead },
        None => QueuePlace::Running,
    }
}
