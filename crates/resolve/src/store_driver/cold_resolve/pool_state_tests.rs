use super::PoolState;
#[test]
fn starts_idle_before_first_round() {
    let state = PoolState::default();
    assert!(!state.done && !state.failed && state.work.is_none());
    assert_eq!((state.round, state.remaining), (0, 0));
}
