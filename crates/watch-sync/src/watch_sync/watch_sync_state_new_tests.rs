// codechi:test zut
use super::watch_sync_test_support::{state, DEBOUNCE};

#[test]
fn starts_healthy_with_nothing_owed() {
    let state = state();
    assert_eq!(state.debounce, DEBOUNCE);
    assert!(state.queued.is_empty() && state.pending.is_empty() && !state.needs_full);
    assert!(state.degraded.is_none() && !state.stopped && !state.recovering && state.in_flight.is_none());
}
