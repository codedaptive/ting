// codechi:test zit
#[allow(unused_imports)]
use super::explore_session_state_tests::emission;
use super::*;
#[test]
fn contract() {
    let mut s = ExploreSessionState::default();
    s.record(emission("/a"));
    s.clear();
    assert!(s.snapshot().is_empty());
}
