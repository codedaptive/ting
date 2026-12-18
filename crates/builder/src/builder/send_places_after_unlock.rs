use std::sync::MutexGuard;

use super::send_queue_places::send_queue_places;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;

pub(super) fn send_places_after_unlock(
    shared: &ServiceShared,
    state: MutexGuard<'_, ServiceState>,
    due: Vec<(u64, u32)>,
) {
    let _sending = shared.place_sends.lock().unwrap_or_else(|e| e.into_inner());
    drop(state);
    send_queue_places(shared, due);
}
