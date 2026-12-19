use ::host_lock::fault_log::{Fault, FaultLog, FaultReason};
use ::host_lock::lockfile::LockRemoval;
use std::path::Path;
use std::time::Duration;

pub(super) fn dead_process_fault(log: &dyn FaultLog, file: &Path, dead: bool, removal: LockRemoval) {
    if dead && removal == LockRemoval::Removed {
        if let Some(state) = file.parent() {
            log.record(&Fault {
                reason: FaultReason::DeadProcess,
                folder: state.to_owned(),
                lost: Duration::ZERO,
            });
        }
    }
}
