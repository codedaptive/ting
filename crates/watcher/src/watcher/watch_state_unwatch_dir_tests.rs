// codechi:test rit
use std::time::{Duration, Instant};

use super::watcher_test_support::{fake_watcher, state_for};
use ::repo_state::git::temp_dir;

#[test]
fn closes_the_watch_and_its_pending_check() {
    let root = temp_dir("unwatch");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    let (watcher, log) = fake_watcher(|_| None);
    state.watcher = Some(watcher);
    state.watch_dir(&root.join("a"), &root.join("a"));
    state.arm_gone_check(&root.join("a"), Instant::now());
    state.unwatch_dir(&root.join("a"));
    state.unwatch_dir(&root.join("a"));
    assert!(state.watched.is_empty());
    assert!(state.gone_checks.is_empty());
    let log = log.lock().unwrap();
    assert_eq!(log.iter().filter(|l| l.starts_with("unwatch")).count(), 1);
}
