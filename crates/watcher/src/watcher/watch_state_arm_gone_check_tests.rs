// codechi:test rit
use std::time::{Duration, Instant};

use super::watcher_test_support::state_for;
use ::repo_state::git::temp_dir;

#[test]
fn one_check_per_burst_for_the_root_or_a_watched_folder_only() {
    let root = temp_dir("gone-check");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    let t0 = Instant::now();
    state.arm_gone_check(&root, t0);
    state.arm_gone_check(&root, t0 + Duration::from_millis(100));
    assert_eq!(state.gone_checks.get(root.as_ref()), Some(&(t0 + Duration::from_millis(200))));
    state.arm_gone_check(&root.join("unwatched"), t0);
    assert!(!state.gone_checks.contains_key(&root.join("unwatched")));
    state.watched.insert(root.join("linked"), root.join("target"));
    state.arm_gone_check(&root.join("linked"), t0);
    assert!(state.gone_checks.contains_key(&root.join("linked")));
}
