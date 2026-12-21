use std::sync::atomic::AtomicBool;

use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use crate::JobKind;

pub(super) fn prior_build(shared: &ServiceShared, key: &HoldKey, cancel: Option<&AtomicBool>) -> bool {
    let mut state = shared.lock();
    while state.building.contains(key) {
        let waiting = state.queue.find_waiting(|job| {
            job.root == key.root && job.folder == key.folder && (job.kind.is_cold() || job.kind == JobKind::Seed)
        });
        if ::shared::stop_requested(cancel)
            || waiting.is_some()
            || state.stopping
            || state.holds.get(key).is_some_and(|hold| hold.closed)
        {
            return true;
        }
        state = shared.wait(state, shared.options.timing.poll);
    }
    false
}
