use std::path::Path;

use super::hold_key::HoldKey;
use super::queued_job::queued_job;
use super::service_shared::ServiceShared;
use super::state_guard::StateGuard;
use super::status_view::StatusView;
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
    let place = match classified_state(shared) {
        Some(state) => {
            if overlay {
                let open = state.queue.find_waiting(|job| {
                    job.kind == JobKind::Open && job.root == key.root && job.folder == key.folder
                });
                if let Some(place) = open.and_then(|job| StatusView::queued_place(&state, &job.id)) {
                    return place;
                }
            }
            queued_job(&state, &key).map(|id| StatusView::build_place(&state, &id))
        }
        None => shared.status_view().queue_place(&key, overlay),
    };
    if let Some(place) = place {
        return place;
    }
    let db = database_path_in(Path::new(&key.root), index_folder(key.folder.as_deref()).as_deref());
    if Store::needs_rebuild(&db) { QueuePlace::OlderFormat } else { QueuePlace::NotQueued }
}

fn classified_state(shared: &ServiceShared) -> Option<StateGuard<'_>> {
    loop {
        let mut state = shared.try_lock_state()?;
        let pending = state.queue.unclassified();
        if pending.is_empty() {
            return Some(state);
        }
        drop(state);
        let classified = crate::queue::classify_jobs(&shared.options.state_dir, pending);
        let mut state = shared.try_lock_state()?;
        state.queue.record_runners(classified);
        shared.notify();
        let due = super::queue_places_due::queue_places_due(&mut state);
        super::send_places_after_unlock::send_places_after_unlock(shared, state, due);
    }
}
