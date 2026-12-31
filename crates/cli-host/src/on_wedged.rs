use ::host_lock::fault_log::{Fault, FaultLog, FaultReason};
use std::path::Path;
use std::time::Duration;

pub(super) fn on_wedged(
    log: &dyn FaultLog,
    state: &Path,
    stalled: Duration,
    kill: impl FnOnce(Duration),
) {
    log.record(&Fault {
        reason: FaultReason::Wedged,
        folder: state.to_owned(),
        lost: stalled,
    });
    kill(stalled);
}
