use std::path::Path;

use super::hold_key::HoldKey;
use super::queued_job::queued_job;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::QueuePlace;
use crate::folder::index_folder;
use crate::registry::{project_layer_of, ProjectKind};
use crate::JobKind;
use ::shared::git::canonical_path;
use ::store::location::database_path_in;
use ::store::Store;

pub(super) fn queue_place_of(shared: &ServiceShared, root: &str, folder: Option<&str>) -> QueuePlace {
    let key = HoldKey::of(&canonical_path(Path::new(root)), folder);
    let overlay = project_layer_of(&shared.options.state_dir, Path::new(&key.root))
        .is_some_and(|layer| layer.kind == ProjectKind::Overlay);
    let state = loop {
        let mut state = shared.lock();
        let pending = state.queue.unclassified();
        if pending.is_empty() {
            break state;
        }
        drop(state);
        let classified = crate::queue::classify_jobs(&shared.options.state_dir, pending);
        let mut state = shared.lock();
        state.queue.record_runners(classified);
        shared.notify();
        let due = super::queue_places_due::queue_places_due(&mut state);
        super::send_places_after_unlock::send_places_after_unlock(shared, state, due);
    };
    if overlay {
        let open = state.queue.find_waiting(|job| {
            job.kind == JobKind::Open && job.root == key.root && job.folder == key.folder
        });
        if let Some(place) = open.and_then(|job| queued_place(&state, &job.id)) {
            return place;
        }
    }
    let Some(id) = queued_job(&state, &key) else {
        drop(state);
        let db = database_path_in(Path::new(&key.root), index_folder(key.folder.as_deref()).as_deref());
        return if Store::needs_rebuild(&db) { QueuePlace::OlderFormat } else { QueuePlace::NotQueued };
    };
    if state.rebuild_jobs.contains(&id) {
        return QueuePlace::NotQueued;
    }
    queued_place(&state, &id).unwrap_or(QueuePlace::Running)
}

fn queued_place(state: &ServiceState, id: &str) -> Option<QueuePlace> {
    let all = state.queue.jobs_ahead(id)?;
    let cold_builds_ahead = state.queue.cold_builds_ahead(id).unwrap_or(0);
    Some(QueuePlace::Queued { jobs_ahead: all.saturating_sub(cold_builds_ahead), cold_builds_ahead })
}
