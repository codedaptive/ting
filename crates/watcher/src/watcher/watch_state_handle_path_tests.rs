// codechi:test rit
use std::time::{Duration, Instant};

use super::watcher_test_support::state_for;
use ::repo_state::git::temp_dir;

#[test]
fn a_file_below_the_root_becomes_a_change() {
    let root = temp_dir("path-file");
    std::fs::write(root.join("a.rs"), "").unwrap();
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    state.handle_path(&root.join("a.rs"), true, Instant::now());
    assert_eq!(state.pending.paths.get("a.rs"), Some(&true));
    assert!(!state.pending.full_rescan);
    assert_eq!(state.tree_refresh_at, None);
}

#[test]
fn churn_under_an_ignored_folder_is_dropped_before_anything_else() {
    let root = temp_dir("path-ignored");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    state.handle_path(&root.join("node_modules/x/a.js"), true, Instant::now());
    state.handle_path(&root.join(".git/objects/ab/cd"), true, Instant::now());
    assert!(state.pending.paths.is_empty());
    assert_eq!(state.flush_at, None);
}

#[test]
fn rit_info_exclude_gets_through_as_a_scope_change() {
    let root = temp_dir("path-exclude");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    state.handle_path(&root.join(".git/info/exclude"), false, Instant::now());
    assert!(state.pending.full_rescan);
}

#[test]
fn a_new_folder_or_the_root_itself_asks_for_a_tree_refresh() {
    let root = temp_dir("path-dirs");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    let now = Instant::now();
    std::fs::create_dir(root.join("fresh")).unwrap();
    state.handle_path(&root.join("fresh"), true, now);
    assert!(state.tree_refresh_at.is_some());
    assert!(state.pending.paths.is_empty(), "a folder is not a file change");
    state.tree_refresh_at = None;
    state.handle_path(&root, false, now);
    assert!(state.tree_refresh_at.is_some());
    assert!(state.gone_checks.contains_key(root.as_ref()));
}

#[test]
fn a_known_folder_with_an_unchanged_target_needs_no_refresh() {
    let root = temp_dir("path-known");
    std::fs::create_dir(root.join("src")).unwrap();
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    state.known_dirs.insert(root.join("src"), root.join("src"));
    state.handle_path(&root.join("src"), false, Instant::now());
    assert_eq!(state.tree_refresh_at, None);
}

#[test]
fn paths_outside_the_root_and_its_links_are_ignored() {
    let root = temp_dir("path-outside");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    state.handle_path(&std::env::temp_dir().join("elsewhere.rs"), true, Instant::now());
    assert!(state.pending.paths.is_empty());
}
