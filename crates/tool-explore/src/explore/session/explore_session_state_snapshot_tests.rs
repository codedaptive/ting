// codechi:test zut
#[allow(unused_imports)]
use super::explore_session_state_tests::emission;
use super::*;
#[test]
fn contract() {
    assert!(ExploreSessionState::default().snapshot().is_empty());
}
