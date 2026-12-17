// codechi:test zit
use std::time::{Duration, Instant};

use super::watch_sync_state_rearm::LOCK_REARM_COOLDOWN;
use super::watch_sync_test_support::state;

#[test]
fn only_a_degrade_by_contention_is_rearmed() {
    let mut state = state();
    let now = Instant::now();
    assert!(!state.rearm(now), "healthy");
    state.degrade("failures".into(), false);
    assert!(!state.rearm(now), "repeated failures are not re-armed");
    state.degrade("held".into(), true);
    assert!(state.rearm(now));
    assert_eq!(state.last_rearm, Some(now));
}

#[test]
fn a_second_try_within_the_cooldown_is_refused() {
    let mut state = state();
    let now = Instant::now();
    state.degrade("held".into(), true);
    assert!(state.rearm(now));
    assert!(!state.rearm(now + LOCK_REARM_COOLDOWN - Duration::from_millis(1)));
    assert!(state.rearm(now + LOCK_REARM_COOLDOWN));
    assert_eq!(LOCK_REARM_COOLDOWN, Duration::from_secs(30));
}
