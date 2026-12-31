// codechi:test zit
use super::watch_sync_test_support::state;

#[test]
fn keeps_the_first_sighting_and_moves_the_latest() {
    let mut state = state();
    state.see("a.rs", 10);
    state.see("a.rs", 40);
    assert_eq!(state.pending.get("a.rs"), Some(&(10, 40)));
}

#[test]
fn a_degraded_driver_marks_nothing() {
    let mut state = state();
    state.stopped = true;
    state.see("a.rs", 10);
    assert!(state.pending.is_empty());
}
