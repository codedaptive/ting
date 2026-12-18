use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use crate::JobKind;

pub(super) fn await_layer_open(shared: &ServiceShared, key: &HoldKey) {
    let mut state = shared.lock();
    while !state.stopping && state.queue.find_waiting(|job| {
        job.kind == JobKind::Open && job.root == key.root && job.folder == key.folder
    }).is_some() {
        state = shared.changed.wait(state).unwrap_or_else(|e| e.into_inner());
    }
}
