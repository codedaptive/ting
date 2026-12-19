use super::{reclaimed_holder_fault, Fault, FaultReason, RecordingFaultLog};
use crate::lockfile::LockRemoval::*;
use std::path::Path;
use std::time::Duration;

#[test]
fn zut_reclaimed_holder_fault_once_per_removed_dead_pid_file() {
    let log = RecordingFaultLog::default();
    for (dead, outcome) in [(false, Removed), (true, Gone), (true, Changed), (true, Busy)] {
        reclaimed_holder_fault(&log, Path::new("/state/server.pid"), dead, outcome);
        assert!(log.faults().is_empty(), "{dead} {outcome:?}");
    }
    let expected = Fault {
        reason: FaultReason::DeadProcess,
        folder: "/state".into(),
        lost: Duration::ZERO,
    };
    for (file, count) in [("/state/server.pid", 1), ("/state/builder.pid", 2)] {
        reclaimed_holder_fault(&log, Path::new(file), true, Removed);
        assert_eq!(log.faults(), vec![expected.clone(); count], "{file}");
    }
}
