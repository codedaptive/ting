// codechi:test rit
use std::path::PathBuf;
use std::time::Duration;

use super::start_service::start_service;
use ::builder::BuilderQueueError;

fn busy() -> BuilderQueueError {
    BuilderQueueError::Busy { path: PathBuf::from("/state/q.db") }
}

#[test]
fn a_dead_builders_lease_is_waited_out() {
    let mut answers = vec![Ok(7), Err(busy()), Err(busy())];
    let mut waits = Vec::new();
    let started = start_service(|| answers.pop().unwrap(), |d| waits.push(d), Duration::from_secs(1), Duration::from_millis(250));
    assert_eq!(started, Ok(7));
    assert_eq!(waits, vec![Duration::from_millis(250); 2]);
}

#[test]
fn busy_past_the_budget_is_returned() {
    let mut waits = Vec::new();
    let started: Result<(), _> =
        start_service(|| Err(busy()), |d| waits.push(d), Duration::from_millis(500), Duration::from_millis(250));
    assert_eq!(started, Err(busy()));
    assert_eq!(waits.len(), 2, "two waits fill the 500 ms budget");
}

#[test]
fn any_other_failure_is_returned_at_once() {
    let mut waits = 0;
    let started: Result<(), _> =
        start_service(|| Err(BuilderQueueError::Kit("broken".into())), |_| waits += 1, Duration::from_secs(1), Duration::from_millis(1));
    assert_eq!(started, Err(BuilderQueueError::Kit("broken".into())));
    assert_eq!(waits, 0);
}
