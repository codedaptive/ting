use super::dead_process_fault::dead_process_fault;
use ::host_lock::fault_log::{Fault, FaultReason, RecordingFaultLog};
use ::host_lock::lockfile::LockRemoval::*;
use std::path::Path;
use std::time::Duration;

#[test]
fn zut_dead_process_fault_once_per_removed_dead_pid_file() {
    let log = RecordingFaultLog::default();
    for (dead, outcome) in [(false, Removed), (true, Gone), (true, Changed), (true, Busy)] {
        dead_process_fault(&log, Path::new("/state/server.pid"), dead, outcome);
        assert!(log.faults().is_empty(), "{dead} {outcome:?}");
    }
    for file in ["/state/server.pid", "/state/builder.pid"] {
        dead_process_fault(&log, Path::new(file), true, Removed);
    }
    assert_eq!(log.faults(), vec![Fault {
        reason: FaultReason::DeadProcess,
        folder: "/state".into(),
        lost: Duration::ZERO,
    }; 2]);
}
