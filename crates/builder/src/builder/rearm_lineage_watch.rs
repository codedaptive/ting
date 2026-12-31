use std::sync::atomic::Ordering;
use std::sync::Arc;

use super::arm_lineage_watch::arm_lineage_watch;
use super::hold_key::HoldKey;
use super::lineage_event::LineageEvent;
use super::service_shared::ServiceShared;

pub(super) fn rearm_lineage_watch(
    shared: &Arc<ServiceShared>,
    key: &HoldKey,
    generation: u64,
    arm: u64,
    event: LineageEvent,
) {
    let next = match event {
        LineageEvent::Same => return,
        LineageEvent::Moved(paths) => {
            Some(arm_lineage_watch(shared, key, generation, arm + 1, paths))
        }
        LineageEvent::Unreadable => None,
    };
    let mut state = shared.lock();
    let live = state.is_live(key, generation);
    let unused = match state.holds.get_mut(key).filter(|hold| live && hold.lineage_arm == arm) {
        Some(hold) => {
            hold.head_moved.store(true, Ordering::SeqCst);
            next.and_then(|watch| {
                hold.lineage_arm = arm + 1;
                std::mem::replace(&mut hold.lineage, watch)
            })
        }
        None => next.flatten(),
    };
    drop(state);
    drop(unused);
}
