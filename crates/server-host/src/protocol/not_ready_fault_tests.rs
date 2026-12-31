use super::not_ready_fault::not_ready_fault;
use super::CallReadiness::*;
use ::host_lock::fault_log::{Fault, FaultReason, RecordingFaultLog};
use std::time::Duration;

#[test]
fn only_guidance_in_place_of_results_costs_a_call() {
    for (answer, expected) in [
        (Ready, None),
        (Building("/root".into()), Some("/root")),
        (CatchingUp("/layer".into()), Some("/layer")),
    ] {
        let log = RecordingFaultLog::default();
        not_ready_fault(answer, Duration::from_millis(375), &log);
        let faults = expected.map(|root| Fault {
            reason: FaultReason::NotReady,
            folder: root.into(),
            lost: Duration::from_millis(375),
        });
        assert_eq!(log.faults(), faults.as_slice(), "{expected:?}");
    }
}
