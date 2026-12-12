use super::queue_places_due::queue_places_due;
use super::send_queue_places::send_queue_places;
use super::service_shared::ServiceShared;

pub(super) fn push_queue_places(shared: &ServiceShared) {
    let due = queue_places_due(&mut shared.lock());
    send_queue_places(shared, due);
}
