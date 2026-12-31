// codechi:test zut
use std::collections::HashMap;
use std::time::Duration;

use super::orphan_faults::orphan_faults;
use super::queue_test_support::job;
use super::JobKind;
use ::host_lock::fault_log::{Fault, FaultReason};

#[test]
fn only_in_flight_jobs_with_a_start_are_orphans() {
    let starts = HashMap::from([("running".into(), 1_000), ("missing".into(), 500)]);
    let fault = Fault {
        reason: FaultReason::DeadProcess,
        folder: "/repo".into(),
        lost: Duration::from_secs(180),
    };
    for (name, rows, expected) in [
        ("waiting", vec![job("waiting", JobKind::Sync, "/wait")], vec![]),
        ("leased", vec![job("running", JobKind::Sync, "/repo")], vec![fault]),
        ("old queue", vec![job("old", JobKind::Sync, "/old")], vec![]),
        ("start without job", vec![], vec![]),
    ] {
        assert_eq!(orphan_faults(&rows, &starts, 181_000), expected, "{name}");
    }
}
