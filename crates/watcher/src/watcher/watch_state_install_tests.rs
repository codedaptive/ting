// codechi:test rit
use std::time::Duration;

use super::degrade_reasons::exhaustion_reason;
use super::watcher_test_support::{fake_watcher, os_error, state_for};
use super::WatchStartError;
use ::repo_state::git::temp_dir;

#[test]
fn a_recursive_start_watches_the_root_once() {
    let root = temp_dir("install-recursive");
    std::fs::create_dir(root.join("src")).unwrap();
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    state.recursive = true;
    let (watcher, log) = fake_watcher(|_| None);
    state.watcher = Some(watcher);
    assert_eq!(state.install(), Ok(()));
    assert_eq!(log.lock().unwrap().clone(), [format!("watch {} Recursive", root.display())]);
}

#[test]
fn a_per_folder_start_watches_each_folder() {
    let root = temp_dir("install-folders");
    std::fs::create_dir(root.join("src")).unwrap();
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    state.recursive = false;
    let (watcher, log) = fake_watcher(|_| None);
    state.watcher = Some(watcher);
    assert_eq!(state.install(), Ok(()));
    assert_eq!(log.lock().unwrap().len(), 2);
}

#[cfg(unix)]
#[test]
fn exhaustion_on_either_strategy_is_a_degraded_start() {
    for recursive in [true, false] {
        let root = temp_dir("install-exhausted");
        let (mut state, _) = state_for(&root, Duration::from_millis(500));
        state.recursive = recursive;
        let (watcher, _) = fake_watcher(|_| Some(os_error(24)));
        state.watcher = Some(watcher);
        assert_eq!(state.install(), Err(WatchStartError::Degraded(exhaustion_reason())), "recursive={recursive}");
    }
}

#[test]
fn a_root_the_os_refuses_is_a_failed_start() {
    for recursive in [true, false] {
        let root = temp_dir("install-refused");
        let (mut state, _) = state_for(&root, Duration::from_millis(500));
        state.recursive = recursive;
        let (watcher, _) = fake_watcher(|_| Some(notify::Error::generic("permission denied")));
        state.watcher = Some(watcher);
        assert!(matches!(state.install(), Err(WatchStartError::Failed(_))), "recursive={recursive}");
    }
}
