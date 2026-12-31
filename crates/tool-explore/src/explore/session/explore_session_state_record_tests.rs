// codechi:test zut
#[allow(unused_imports)]
use super::explore_session_state_tests::emission;
use super::*;
#[test]
fn contract() {
    let mut s = ExploreSessionState::default();
    assert_eq!(s.record(emission("/a")).unwrap().index, 1);
}
