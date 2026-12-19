use std::path::Path;
use std::time::Duration;

use ::host_lock::fault_log::{Fault, FaultLog, FaultReason};
use ::host_lock::lockfile::LockRemoval;

pub(super) fn reclaimed_holder_fault(log: &dyn FaultLog, file: &Path, dead_holder: bool, removal: LockRemoval) {
    if !dead_holder || removal != LockRemoval::Removed {
        return;
    }
    if let Some(state_dir) = file.parent() {
        log.record(&Fault { reason: FaultReason::DeadProcess, folder: state_dir.to_owned(), lost: Duration::ZERO });
    }
}
