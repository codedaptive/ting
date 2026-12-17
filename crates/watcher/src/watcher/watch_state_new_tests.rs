// codechi:test rit
use std::time::Duration;

use super::watcher_test_support::state_for;
use ::repo_state::git::temp_dir;

#[test]
fn rit_starts_idle_with_the_platforms_strategy() {
    let root = temp_dir("state-new");
    let (state, _) = state_for(&root, Duration::from_millis(700));
    assert_eq!(state.recursive, cfg!(any(target_os = "macos", windows)));
    assert_eq!(state.debounce, Duration::from_millis(700));
    assert!(state.watcher.is_none() && state.watched.is_empty() && state.pending.paths.is_empty());
    assert_eq!(state.next_deadline(), None);
    assert!(!state.stopped);
}
