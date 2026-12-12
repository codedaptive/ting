use super::queue_places_due::queue_places_due;
use super::service_shared::ServiceShared;

pub(super) fn push_queue_places(shared: &ServiceShared) {
    let mut state = shared.lock();
    let due = queue_places_due(&mut state);
    shared.send_places_after_unlock(state, due);
}
