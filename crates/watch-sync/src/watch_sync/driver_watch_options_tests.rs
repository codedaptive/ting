// codechi:test rit
use std::sync::{Arc, Mutex};

use super::driver_watch_options::driver_watch_options;
use super::watch_sync_test_support::state;
use super::WatchSyncOptions;
use ::repo_state::git::temp_dir;
use ::shared::{FileRecord, Language};

#[test]
fn on_seen_marks_the_file_pending() {
    let root = temp_dir("driver-options-seen");
    let shared = Arc::new(Mutex::new(state()));
    let options = driver_watch_options(&root, &WatchSyncOptions::default(), &shared);
    (options.on_seen.unwrap())("src/a.rs");
    assert!(shared.lock().unwrap().pending.contains_key("src/a.rs"));
}

#[test]
fn the_watchers_own_degrade_clears_the_pending_files_and_is_passed_on() {
    let root = temp_dir("driver-options-degrade");
    let shared = Arc::new(Mutex::new(state()));
    shared.lock().unwrap().see("src/a.rs", 1);
    let heard: Arc<Mutex<Vec<String>>> = Arc::default();
    let log = heard.clone();
    let mut given = WatchSyncOptions::default();
    given.watch.on_degraded = Some(Arc::new(move |reason: &str| log.lock().unwrap().push(reason.to_string())));
    let options = driver_watch_options(&root, &given, &shared);
    (options.on_degraded.unwrap())("folder gone");
    assert!(shared.lock().unwrap().pending.is_empty(), "the degrade reason is the banner now");
    assert_eq!(*heard.lock().unwrap(), ["folder gone"]);
}

#[test]
fn only_the_metadata_guard_depends_on_the_switch_when_a_lookup_is_present() {
    let root = temp_dir("driver-options-guard");
    let shared = Arc::new(Mutex::new(state()));
    let mut given = WatchSyncOptions { metadata_guard: true, ..WatchSyncOptions::default() };
    let without_lookup = driver_watch_options(&root, &given, &shared);
    assert!(without_lookup.is_unchanged.is_none());
    assert!(without_lookup.is_recorded.is_none());
    given.indexed_record = Some(Arc::new(|rel| {
        (rel == "tool").then(|| FileRecord {
            path: "tool".into(),
            content_hash: "h".into(),
            language: Language::Python,
            size: 20,
            modified_at: 1,
            indexed_at: 1,
            node_count: 0,
            errors: None,
            test_level: None,
            generated: Some(false),
            reads_env: None,
        })
    }));
    for (enabled, guarded) in [(true, true), (false, false)] {
        given.metadata_guard = enabled;
        let options = driver_watch_options(&root, &given, &shared);
        assert_eq!(options.is_unchanged.is_some(), guarded, "guard enabled: {enabled}");
        let recorded = options.is_recorded.unwrap();
        assert!(recorded("tool"), "guard enabled: {enabled}");
        assert!(!recorded("Makefile"), "guard enabled: {enabled}");
    }
}
