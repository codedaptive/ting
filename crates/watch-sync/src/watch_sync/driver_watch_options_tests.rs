// codechi:test rit
use std::sync::{Arc, Mutex};

use super::driver_watch_options::driver_watch_options;
use super::watch_sync_test_support::state;
use super::WatchSyncOptions;
use ::repo_state::git::temp_dir;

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
fn the_guard_needs_both_the_switch_and_a_record_lookup() {
    let root = temp_dir("driver-options-guard");
    let shared = Arc::new(Mutex::new(state()));
    let lookup = Some(Arc::new(|_: &str| None) as Arc<dyn Fn(&str) -> _ + Send + Sync>);
    let on = |metadata_guard, indexed_record| WatchSyncOptions { metadata_guard, indexed_record, ..WatchSyncOptions::default() };
    assert!(driver_watch_options(&root, &on(true, lookup.clone()), &shared).is_unchanged.is_some());
    assert!(driver_watch_options(&root, &on(false, lookup), &shared).is_unchanged.is_none());
    assert!(driver_watch_options(&root, &on(true, None), &shared).is_unchanged.is_none());
}
