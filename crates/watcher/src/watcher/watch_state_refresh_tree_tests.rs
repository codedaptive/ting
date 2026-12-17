// codechi:test rit
use std::time::Duration;

use super::watcher_test_support::{fake_watcher, state_for};
use ::repo_state::git::temp_dir;

#[test]
fn adds_new_folders_and_closes_ones_that_left_the_scope() {
    let root = temp_dir("refresh-tree");
    std::fs::create_dir_all(root.join("src")).unwrap();
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    state.recursive = false;
    let (watcher, _) = fake_watcher(|_| None);
    state.watcher = Some(watcher);
    state.refresh_tree();
    assert!(state.watched.contains_key(root.as_ref()));
    assert!(state.watched.contains_key(&root.join("src")));
    std::fs::create_dir_all(root.join("lib")).unwrap();
    std::fs::remove_dir_all(root.join("src")).unwrap();
    state.refresh_tree();
    assert!(state.watched.contains_key(&root.join("lib")));
    assert!(!state.watched.contains_key(&root.join("src")));
    assert!(state.known_dirs.contains_key(&root.join("lib")));
}

#[cfg(unix)]
#[test]
fn a_retargeted_link_is_watched_anew() {
    let base = temp_dir("refresh-relink");
    let root = base.join("root");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(base.join("one")).unwrap();
    std::fs::create_dir_all(base.join("two")).unwrap();
    std::os::unix::fs::symlink(base.join("one"), root.join("link")).unwrap();
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    state.recursive = true;
    let (watcher, log) = fake_watcher(|_| None);
    state.watcher = Some(watcher);
    state.refresh_tree();
    assert_eq!(state.watched.get(&root.join("link")), Some(&base.join("one")));
    std::fs::remove_file(root.join("link")).unwrap();
    std::os::unix::fs::symlink(base.join("two"), root.join("link")).unwrap();
    state.refresh_tree();
    assert_eq!(state.watched.get(&root.join("link")), Some(&base.join("two")));
    assert_eq!(log.lock().unwrap().iter().filter(|l| l.starts_with("unwatch")).count(), 1);
}
