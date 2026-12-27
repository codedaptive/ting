// codechi:test rit
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::watcher_test_support::state_for;
use ::repo_state::git::temp_dir;

#[test]
fn source_edits_and_recorded_scripts_losing_their_shebang_join_the_quick_burst() {
    let root = temp_dir("change-source");
    std::fs::write(root.join("tool"), "print(1)\n").unwrap();
    for rel in ["src/a.rs", "tool"] {
        let (mut state, _) = state_for(&root, Duration::from_millis(2000));
        state.is_recorded = Some(Arc::new(|rel| rel == "tool"));
        let now = Instant::now();
        state.handle_change(rel, false, now);
        assert_eq!(state.pending.paths.get(rel), Some(&false), "{rel}");
        assert_eq!(state.flush_at, Some(now + Duration::from_millis(300)), "{rel}");
        assert!(!state.pending.full_rescan, "{rel}");
    }
}

#[test]
fn ignored_paths_and_existing_unrecorded_non_sources_schedule_nothing() {
    let root = temp_dir("change-ignored");
    std::fs::write(root.join("notes.txt"), "").unwrap();
    std::fs::write(root.join("Makefile"), "all:\n").unwrap();
    for rel in ["Makefile", "notes.txt", "node_modules/x/index.js", ".codegraph/codegraph.db-journal", ".git/index"] {
        let (mut state, _) = state_for(&root, Duration::from_millis(2000));
        state.handle_change(rel, false, Instant::now());
        assert!(state.pending.paths.is_empty(), "{rel}");
        assert_eq!(state.flush_at, None, "{rel}");
        assert!(!state.pending.full_rescan, "{rel}");
    }
}

#[test]
fn a_gone_non_source_path_may_have_been_a_folder_so_it_asks_for_a_rescan() {
    let root = temp_dir("change-removed-dir");
    let (mut state, _) = state_for(&root, Duration::from_millis(2000));
    state.handle_change("src/old-module", false, Instant::now());
    assert!(state.pending.full_rescan);
    assert!(state.pending.paths.is_empty());
    assert!(state.flush_at.is_some());
}

#[test]
fn rit_a_scope_file_rebuilds_the_scope_and_asks_for_a_rescan() {
    let root = temp_dir("change-scope");
    let (mut state, _) = state_for(&root, Duration::from_millis(2000));
    let now = Instant::now();
    state.handle_change("gen/a.rs", false, now);
    assert_eq!(state.pending.paths.len(), 1, "in scope before the .gitignore edit");
    std::fs::write(root.join(".gitignore"), "gen/\n").unwrap();
    state.handle_change(".gitignore", false, now);
    assert!(state.pending.full_rescan);
    assert!(state.tree_refresh_at.is_some());
    state.handle_change("gen/b.rs", false, now);
    assert!(!state.pending.paths.contains_key("gen/b.rs"), "out of scope after it");
    let published = state.shared.scope.lock().unwrap().clone().unwrap();
    assert!(published.ignores("gen/b.rs"), "the rebuilt scope is the one the handle hands out");
}

#[test]
fn on_seen_hears_of_each_source_event_before_the_debounce() {
    let root = temp_dir("change-on-seen");
    let (mut state, _) = state_for(&root, Duration::from_millis(2000));
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let log = seen.clone();
    state.on_seen = Some(Arc::new(move |rel: &str| log.lock().unwrap().push(rel.to_string())));
    let now = Instant::now();
    state.handle_change("src/a.rs", false, now);
    state.handle_change("notes.txt", false, now);
    state.handle_change("src/a.rs", false, now);
    assert_eq!(*seen.lock().unwrap(), ["src/a.rs", "src/a.rs"], "source events only, each one");
}

#[test]
fn an_event_whose_metadata_still_matches_the_index_is_dropped() {
    let root = temp_dir("change-unchanged");
    let (mut state, _) = state_for(&root, Duration::from_millis(2000));
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let log = seen.clone();
    state.on_seen = Some(Arc::new(move |rel: &str| log.lock().unwrap().push(rel.to_string())));
    state.is_unchanged = Some(Arc::new(|rel: &str| rel == "src/read.rs"));
    let now = Instant::now();
    state.handle_change("src/read.rs", false, now);
    assert!(state.pending.paths.is_empty());
    assert_eq!(state.flush_at, None);
    state.handle_change("src/edited.rs", false, now);
    assert_eq!(state.pending.paths.keys().collect::<Vec<_>>(), ["src/edited.rs"]);
    assert_eq!(*seen.lock().unwrap(), ["src/edited.rs"], "a dropped event is not seen either");
}
