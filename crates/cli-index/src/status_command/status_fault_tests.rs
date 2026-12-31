use super::status_fault::status_fault;
use super::status_part::StatusPart::{Changes, Counts, Index, LayerBuild};
use ::host_lock::fault_log::{Fault, FaultReason, RecordingFaultLog};
use std::path::Path;
use std::time::Duration;

#[test]
fn status_logs_once_only_for_omitted_parts() {
    let expected = Fault {
        reason: FaultReason::StatusDeadline,
        folder: "/repo".into(),
        lost: Duration::from_millis(2110),
    };
    for (parts, late, count) in [
        (&[][..], &[][..], 0),
        (&[Index], &[], 1),
        (&[Counts, Changes], &[], 1),
        (&[], &["indexSync"], 1),
        (&[Index, LayerBuild], &["layerBuild"], 1),
    ] {
        let log = RecordingFaultLog::default();
        status_fault(parts, late, Path::new("/repo"), Duration::from_millis(2110), &log);
        assert_eq!(log.faults(), vec![expected.clone(); count], "{parts:?} {late:?}");
    }
}
