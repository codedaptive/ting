use super::on_wedged::on_wedged;
use ::host_lock::fault_log::{Fault, FaultReason, RecordingFaultLog};
use std::path::Path;
use std::time::Duration;

#[test]
fn zut_on_wedged_logs_the_silence_before_killing() {
    let log = RecordingFaultLog::default();
    let mut killed = None;
    on_wedged(&log, Path::new("/state"), Duration::from_secs(71), |stalled| {
        assert_eq!(log.faults(), [Fault {
            reason: FaultReason::Wedged,
            folder: "/state".into(),
            lost: Duration::from_secs(71),
        }]);
        killed = Some(stalled);
    });
    assert_eq!(killed, Some(Duration::from_secs(71)));
}
