// codechi:test rit
use std::time::{Duration, Instant};

use super::watcher_test_support::state_for;
use ::repo_state::git::temp_dir;

#[test]
fn the_earliest_armed_deadline() {
    let root = temp_dir("deadline");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    let t0 = Instant::now();
    state.flush_at = Some(t0 + Duration::from_millis(300));
    assert_eq!(state.next_deadline(), state.flush_at);
    state.arm_gone_check(&root, t0);
    assert_eq!(state.next_deadline(), Some(t0 + Duration::from_millis(200)));
    state.schedule_tree_refresh(t0);
    assert_eq!(state.next_deadline(), Some(t0 + Duration::from_millis(50)));
}
