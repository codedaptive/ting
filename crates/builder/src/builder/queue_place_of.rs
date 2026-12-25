use std::path::Path;

use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::state_guard::StateGuard;
use super::status_view::StatusView;
use super::QueuePlace;
use crate::folder::index_folder;
use crate::registry::own_layer_folder;
use ::shared::git::{canonical_path, default_vcs};
use ::store::location::database_path_in;
use ::store::Store;

pub(super) fn queue_place_of(shared: &ServiceShared, root: &str, folder: Option<&str>) -> QueuePlace {
    let key = HoldKey::of(&canonical_path(Path::new(root)), folder);
    let layered = own_layer_folder(&default_vcs(), Path::new(&key.root));
    let view = match classified_state(shared) {
        Some(state) => std::sync::Arc::new(StatusView::new(&state)),
        None => shared.status_view(),
    };
    if let Some(place) = view.queue_place(&key, layered, &shared.options.state_dir) {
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
