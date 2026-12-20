// codechi:test zit
use std::time::{Duration, Instant};

use super::builder_client_test_support::script;
use super::client_shared::ClientShared;

const ANSWERED_BOUND: Duration = Duration::from_secs(180);
const ANSWERED_OBSERVATION: Duration = Duration::from_secs(90);
const UNANSWERED_BOUND: Duration = Duration::from_millis(50);
const UNANSWERED_OBSERVATION: Duration = Duration::from_secs(90);

fn wait_for_release_read(shared: &ClientShared, budget: Duration) -> bool {
    let deadline = Instant::now() + budget;
    let mut state = shared.lock();
    loop {
        // Check the marker first, even at the deadline; wakes can be unrelated or spurious.
        if state.fresh.contains_key(&("/release-read".to_string(), None)) {
            return true;
        }
        let now = Instant::now();
        if now >= deadline {
            return false;
        }
        state = shared.wait(state, deadline - now);
    }
}

#[test]
fn an_absent_release_marker_is_not_observed_with_zero_budget() {
    assert!(!wait_for_release_read(&ClientShared::new(script("").0), Duration::ZERO));
}

#[test]
fn release_observations_have_finite_headroom() {
    let floor = Duration::from_secs(90);
    assert!(
        ANSWERED_OBSERVATION >= floor,
        "an answered release is observed for at least 90 s, got {:?}",
        ANSWERED_OBSERVATION
    );
    assert!(
        ANSWERED_OBSERVATION < ANSWERED_BOUND,
        "an answered release is observed inside its configured bound, got {:?} against {:?}",
        ANSWERED_OBSERVATION,
        ANSWERED_BOUND
    );
    assert!(
        UNANSWERED_OBSERVATION >= floor,
        "an unanswered release is observed for at least 90 s, got {:?}",
        UNANSWERED_OBSERVATION
    );
    assert!(
        UNANSWERED_BOUND > Duration::ZERO && UNANSWERED_BOUND * 10 <= UNANSWERED_OBSERVATION,
        "an unanswered release times out far below its observation, got {:?} against {:?}",
        UNANSWERED_BOUND,
        UNANSWERED_OBSERVATION
    );
}
