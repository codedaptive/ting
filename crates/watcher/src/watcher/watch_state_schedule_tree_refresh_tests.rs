// codechi:test rit
use std::time::{Duration, Instant};

use super::watcher_test_support::state_for;
use ::repo_state::git::temp_dir;

#[test]
fn one_refresh_per_burst_and_none_once_stopped() {
    let root = temp_dir("schedule-tree");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    let t0 = Instant::now();
    state.schedule_tree_refresh(t0);
    state.schedule_tree_refresh(t0 + Duration::from_millis(40));
    assert_eq!(state.tree_refresh_at, Some(t0 + Duration::from_millis(50)));
    state.tree_refresh_at = None;
    state.stopped = true;
    state.schedule_tree_refresh(t0);
    assert_eq!(state.tree_refresh_at, None);
}
