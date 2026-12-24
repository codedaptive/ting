use super::hold_key::HoldKey;
use super::service_state::ServiceState;
use crate::JobKind;

pub(super) fn settle_owed(state: &mut ServiceState, key: &HoldKey) {
    let next = state.queue.find_waiting(|job| {
        job.kind == JobKind::Open && job.root == key.root && job.folder == key.folder
    });
    if next.is_none() {
        state.layer_builds_owed.remove(key);
    }
}
