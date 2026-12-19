use super::unreachable_fault;
use ::host_lock::fault_log::{Fault, FaultReason, RecordingFaultLog};
use std::path::Path;
use std::time::Duration;

#[test]
fn zut_unreachable_fault_only_when_the_connection_failed() {
    let state = Path::new("/state");
    let root = Path::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    for (reached, target, expected) in [
        (true, Some(root), None),
        (false, Some(root), Some(root)),
        (false, None, Some(state)),
    ] {
        let log = RecordingFaultLog::default();
        unreachable_fault(&log, state, target, reached, Duration::from_millis(29340));
        assert_eq!(log.faults(), expected.map(|folder| Fault {
            reason: FaultReason::Unreachable,
            folder: folder.to_owned(),
            lost: Duration::from_millis(29340),
        }).as_slice(), "{reached} {target:?}");
    }
}
