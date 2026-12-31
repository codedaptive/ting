use super::queue_places_due::queue_places_due;
use super::send_places_after_unlock::send_places_after_unlock;
use super::service_shared::ServiceShared;

pub(super) fn push_queue_places(shared: &ServiceShared) {
    let mut state = shared.lock();
    let due = queue_places_due(&mut state);
    send_places_after_unlock(shared, state, due);
}
