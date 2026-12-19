use ::host_lock::fault_log::{Fault, FaultLog, FaultReason};
use std::path::Path;
use std::time::Duration;

pub fn unreachable_fault(
    log: &dyn FaultLog,
    state: &Path,
    root: Option<&Path>,
    reached: bool,
    lost: Duration,
) {
    if !reached {
        log.record(&Fault {
            reason: FaultReason::Unreachable,
            folder: root.filter(|path| path.is_absolute()).unwrap_or(state).to_owned(),
            lost,
        });
    }
}
