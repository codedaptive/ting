// codechi:test zut
use std::path::Path;
use std::time::Duration;

use super::reclaimed_holder_fault::reclaimed_holder_fault;
use ::host_lock::fault_log::{Fault, FaultReason, RecordingFaultLog};
use ::host_lock::lockfile::LockRemoval::*;

#[test]
fn a_dead_holders_builder_pid_is_one_dead_process_line_only_when_this_process_removed_it() {
    let log = RecordingFaultLog::default();
    let file = Path::new("/state/builder.pid");
    for (dead_holder, removal) in [(false, Removed), (true, Gone), (true, Changed), (true, Busy)] {
        reclaimed_holder_fault(&log, file, dead_holder, removal);
        assert!(log.faults().is_empty(), "{dead_holder} {removal:?}");
    }
    reclaimed_holder_fault(&log, file, true, Removed);
    let dead = Fault { reason: FaultReason::DeadProcess, folder: "/state".into(), lost: Duration::ZERO };
    assert_eq!(log.faults(), vec![dead]);
}
