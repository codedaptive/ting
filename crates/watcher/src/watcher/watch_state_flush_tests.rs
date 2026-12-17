// codechi:test rit
use std::time::Duration;

use super::watcher_test_support::state_for;
use super::ChangeSet;
use ::repo_state::git::temp_dir;

#[test]
fn an_empty_burst_is_not_emitted() {
    let root = temp_dir("flush-nothing");
    let (mut state, emitted) = state_for(&root, Duration::from_millis(500));
    state.flush();
    assert!(emitted.lock().unwrap().is_empty());
}

#[test]
fn a_rescan_alone_is_emitted() {
    let root = temp_dir("flush-rescan");
    let (mut state, emitted) = state_for(&root, Duration::from_millis(500));
    state.pending.full_rescan = true;
    state.flush();
    assert_eq!(emitted.lock().unwrap().clone(), vec![ChangeSet { full_rescan: true, ..ChangeSet::default() }]);
}

#[test]
fn a_burst_is_emitted_and_the_next_one_starts_empty() {
    let root = temp_dir("flush-burst");
    std::fs::write(root.join("a.rs"), "").unwrap();
    let (mut state, emitted) = state_for(&root, Duration::from_millis(500));
    state.pending.record("a.rs", false);
    state.flush();
    state.flush();
    assert_eq!(emitted.lock().unwrap().clone(), vec![ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() }]);
}
