use std::path::Path;
use std::sync::Arc;

use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::state_guard::StateGuard;
use super::status_view::StatusView;
use super::QueuePlace;
use crate::registry::{project_layer_of, ProjectKind};

pub(super) fn queued_place_of(shared: &ServiceShared, key: &HoldKey) -> Option<QueuePlace> {
    let dir = &shared.options.state_dir;
    let overlay = project_layer_of(dir, Path::new(&key.root)).is_some_and(|layer| layer.kind == ProjectKind::Overlay);
    let view = match classified_state(shared) {
        Some(state) => Arc::new(StatusView::new(&state)),
        None => shared.status_view(),
    };
    view.queue_place(key, overlay, dir)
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
