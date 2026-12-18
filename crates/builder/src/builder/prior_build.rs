use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use crate::JobKind;

pub(super) fn prior_build(shared: &ServiceShared, key: &HoldKey) -> bool {
    let mut state = shared.lock();
    while state.building.contains(key) {
        let waiting = state.queue.find_waiting(|job| {
            job.root == key.root && job.folder == key.folder && (job.kind.is_cold() || job.kind == JobKind::Seed)
        });
        if waiting.is_some() || state.stopping || state.holds.get(key).is_some_and(|hold| hold.closed) {
            return true;
        }
        state = shared.changed.wait(state).unwrap_or_else(|e| e.into_inner());
    }
    false
}
