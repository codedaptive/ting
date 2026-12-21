// codechi:test zit
use std::time::Instant;

use super::builder_test_support::{default_key, service, LONG};
use super::hold::Hold;
use crate::{JobKind, Lane, Runner};

#[test]
#[ignore = "wide: starts a BuilderService with its dispatcher and runner threads, a real queue file and a real Recover job, and waits on their events under a 60 s deadline"]
fn a_runner_stays_until_the_repo_hold_closes() {
    let (service, recorded) = service("dispatch-hold");
    let key = default_key("/held");
    {
        let mut state = service.shared.lock();
        state.holds.insert(key.clone(), Hold::opening(1));
        state.queue.enqueue(JobKind::Recover, "/held", None, &[]).unwrap();
    }
    service.shared.notify();
    assert!(recorded.jobs.wait_for_within(LONG, |lines| lines.len() == 2));
    let deadline = Instant::now() + LONG;
    let mut state = service.shared.lock();
    while !state.queue.is_idle() {
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(!left.is_zero());
        state = service.shared.wait(state, left);
    }
    assert!(state.live_runners.contains(&Runner { repo: "/held".into(), lane: Lane::Base, root: "/held".into(), folder: None }));
    state.holds.remove(&key);
    service.shared.notify();
    while !state.live_runners.is_empty() {
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(!left.is_zero());
        state = service.shared.wait(state, left);
    }
    assert_eq!(state.runners_left, 1);
}
