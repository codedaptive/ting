// codechi:test zit
use std::sync::Arc;

use super::builder_test_support::{service_with, LONG};
use crate::JobKind;

#[test]
fn every_runner_logs_start_before_waiting_for_the_gate() {
    let (service, recorded) = service_with("job-gate", |options| {
        let gate = options.state_dir.join("gate");
        options.env = Arc::new(move |name| {
            (name == "CCTING_BUILDER_PROCESS_TEST_JOB_GATE").then(|| gate.to_string_lossy().into_owned())
        });
    });
    {
        let mut state = service.shared.lock();
        for root in ["/one", "/two"] {
            state.queue.enqueue(JobKind::Recover, root, None, &[]).unwrap();
        }
    }
    service.shared.notify();
    assert!(recorded.jobs.wait_for_within(LONG, |lines| lines.len() >= 2));
    assert!(recorded.jobs.all().iter().all(|line| line.contains("job start recover")));
    assert_eq!(service.runners().len(), 2);
    std::fs::write(recorded.options.state_dir.join("gate"), "").unwrap();
    assert!(recorded.jobs.wait_for_within(LONG, |lines| lines.len() == 4));
}
