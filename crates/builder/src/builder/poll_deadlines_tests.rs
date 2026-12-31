// codechi:test zit
use std::time::Duration;

use super::builder_test_support::idle_shared_with;
use super::job_clock::JobClock;
use super::job_deadline::job_deadline;
use super::poll_deadlines::poll_deadlines;
use crate::JobKind;

#[test]
fn an_in_thread_overrun_fails_the_job_logs_once_and_requests_exit() {
    let (shared, recorded) = idle_shared_with("deadline-tick", |options| {
        options.timing.deadline_grace = Duration::ZERO;
    });
    let mut state = shared.lock();
    let kind = JobKind::ColdBuild;
    let id = state.queue.enqueue(kind, "/late", None, &[]).unwrap();
    assert_eq!(state.queue.lease_next().unwrap().id, id);
    state.job_clocks.insert(id.clone(), JobClock {
        kind,
        root: "/late".into(),
        started_ms: 0,
        deadline: job_deadline(kind, &shared.options.timing),
        stopped_ms: Some(1),
        stop: Some("deadline".into()),
        ended: false,
    });
    drop(state);
    poll_deadlines(&shared);
    poll_deadlines(&shared);
    assert_eq!(recorded.logs.all().len(), 1);
    assert_eq!(recorded.jobs.all().len(), 1);
    assert!(recorded.jobs.all()[0].contains(" tool fault cold-build /late:"));
    let state = shared.lock();
    assert!(!state.stopping);
    assert!(state.queue.state().running.is_empty());
    assert_eq!(state.deadline_exit.as_ref(), recorded.logs.all().first());
}
