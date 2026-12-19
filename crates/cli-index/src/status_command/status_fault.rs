use super::status_part::StatusPart;
use ::host_lock::fault_log::{Fault, FaultLog, FaultReason};
use std::path::Path;
use std::time::Duration;

pub(super) fn status_fault(
    parts: &[StatusPart],
    builder_late: &[&str],
    root: &Path,
    lost: Duration,
    log: &dyn FaultLog,
) {
    if !parts.is_empty() || !builder_late.is_empty() {
        log.record(&Fault { reason: FaultReason::StatusDeadline, folder: root.to_owned(), lost });
    }
}
