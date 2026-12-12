use super::service_shared::ServiceShared;

pub(super) fn queue_empty(shared: &ServiceShared) -> bool {
    let state = shared.lock();
    state.queue.is_idle() && state.building.is_empty()
}
