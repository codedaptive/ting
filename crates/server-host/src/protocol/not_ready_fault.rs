use super::CallReadiness;
use ::host_lock::fault_log::{Fault, FaultLog, FaultReason};
use std::time::Duration;

pub(super) fn not_ready_fault(answer: CallReadiness, lost: Duration, log: &dyn FaultLog) {
    let folder = match answer {
        CallReadiness::Ready => return,
        CallReadiness::Building(root) | CallReadiness::CatchingUp(root) => root,
    };
    log.record(&Fault { reason: FaultReason::NotReady, folder, lost });
}
