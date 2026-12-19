use super::{Fault, FaultLog, FaultReason};
use crate::lockfile::LockRemoval;
use std::path::Path;
use std::time::Duration;

pub fn reclaimed_holder_fault(
    log: &dyn FaultLog,
    file: &Path,
    dead_holder: bool,
    removal: LockRemoval,
) {
    if !dead_holder || removal != LockRemoval::Removed {
        return;
    }
    if let Some(folder) = file.parent() {
        log.record(&Fault {
            reason: FaultReason::DeadProcess,
            folder: folder.to_owned(),
            lost: Duration::ZERO,
        });
    }
}
