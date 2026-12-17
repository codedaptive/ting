// codechi:test rit
use std::time::Duration;

use super::degrade_reasons::exhaustion_reason;
use super::watcher_test_support::{fake_watcher, os_error, state_for};
use ::repo_state::git::temp_dir;

#[test]
fn watches_up_to_the_cap_and_warns_once_past_it() {
    let root = temp_dir("watch-cap");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    let (watcher, log) = fake_watcher(|_| None);
    state.watcher = Some(watcher);
    state.max_watches = 2;
    for name in ["a", "b", "c", "d"] {
        state.watch_dir(&root.join(name), &root.join(name));
    }
    assert_eq!(state.watched.len(), 2);
    assert!(state.cap_warned);
    assert_eq!(log.lock().unwrap().len(), 2);
    state.watch_dir(&root.join("a"), &root.join("a"));
    assert_eq!(log.lock().unwrap().len(), 2, "an already watched folder is not watched twice");
}

#[test]
fn the_inotify_limit_stops_further_watches_without_degrading() {
    let root = temp_dir("watch-limit");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    let full = root.join("full");
    let (watcher, log) = fake_watcher(move |p| (p == full).then(|| notify::Error::new(notify::ErrorKind::MaxFilesWatch)));
    state.watcher = Some(watcher);
    state.watch_dir(&root.join("ok"), &root.join("ok"));
    state.watch_dir(&root.join("full"), &root.join("full"));
    state.watch_dir(&root.join("later"), &root.join("later"));
    assert!(state.inotify_limit_warned);
    assert_eq!(log.lock().unwrap().len(), 1);
    assert!(!state.stopped);
}

#[cfg(unix)]
#[test]
fn exhaustion_degrades_and_a_single_unreadable_folder_is_skipped() {
    let root = temp_dir("watch-exhausted");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    let denied = root.join("denied");
    let (watcher, _) = fake_watcher(move |p| Some(if p == denied { os_error(13) } else { os_error(24) }));
    state.watcher = Some(watcher);
    state.watch_dir(&root.join("denied"), &root.join("denied"));
    assert!(!state.stopped);
    state.watch_dir(&root.join("x"), &root.join("x"));
    assert!(state.stopped);
    assert_eq!(state.shared.degraded.lock().unwrap().clone(), Some(exhaustion_reason()));
}
