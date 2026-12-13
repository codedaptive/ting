use std::sync::{Arc, Mutex};

use watch_sync_hooks::{driver_watch_options, WatchSyncOptions};
use watch_sync_schedule::WatchSyncState;
use std::time::{Duration, UNIX_EPOCH};
use shared::{FileRecord, Language};
use shared::test_support::TempDir;

#[test]
fn the_watchers_own_degrade_clears_the_pending_files_and_is_passed_on() {
    let root = &TempDir::new("driver-options-degrade").path;
    let shared = Arc::new(Mutex::new(WatchSyncState::new(Duration::from_secs(1))));
    let heard: Arc<Mutex<Vec<String>>> = Arc::default();
    let log = heard.clone();
    let mut given = WatchSyncOptions::default();
    given.watch.on_degraded = Some(Arc::new(move |reason: &str| log.lock().unwrap().push(reason.to_string())));
    let options = driver_watch_options(root, &given, &shared);
    (options.on_seen.unwrap())("src/a.rs");
    assert_eq!(shared.lock().unwrap().pending_files()[0].path, "src/a.rs");
    (options.on_degraded.unwrap())("folder gone");
    assert!(shared.lock().unwrap().pending_files().is_empty(), "the degrade reason is the banner now");
    assert_eq!(*heard.lock().unwrap(), ["folder gone"]);
}

#[test]
fn the_guard_needs_both_the_switch_and_a_record_lookup() {
    let root = &TempDir::new("driver-options-guard").path;
    let shared = Arc::new(Mutex::new(WatchSyncState::new(Duration::from_secs(1))));
    assert_eq!(WatchSyncOptions::default().metadata_guard, cfg!(windows));
    let lookup = Some(Arc::new(|_: &str| None) as Arc<dyn Fn(&str) -> _ + Send + Sync>);
    let on = |metadata_guard, indexed_record| WatchSyncOptions { metadata_guard, indexed_record, ..WatchSyncOptions::default() };
    assert!(driver_watch_options(root, &on(true, lookup.clone()), &shared).is_unchanged.is_some());
    assert!(driver_watch_options(root, &on(false, lookup), &shared).is_unchanged.is_none());
    assert!(driver_watch_options(root, &on(true, None), &shared).is_unchanged.is_none());
}

fn record_of(path: &std::path::Path) -> FileRecord {
    let metadata = std::fs::metadata(path).unwrap();
    let modified_at = metadata.modified().unwrap().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64;
    FileRecord {
        path: "a.rs".into(),
        content_hash: "h".into(),
        language: Language::Rust,
        size: metadata.len(),
        modified_at,
        indexed_at: 1,
        node_count: 0,
        errors: None,
        generated: Some(false),
    }
}

#[test]
fn a_file_as_indexed_is_unchanged_and_an_edit_or_a_removal_is_not() {
    let root = &TempDir::new("metadata-guard").path;
    std::fs::write(root.join("a.rs"), "fn a() {}\n").unwrap();
    let record = record_of(&root.join("a.rs"));
    let options = WatchSyncOptions {
        metadata_guard: true,
        indexed_record: Some(Arc::new(move |rel| (rel == "a.rs").then(|| record.clone()))),
        ..Default::default()
    };
    let state = Arc::new(Mutex::new(WatchSyncState::new(Duration::from_secs(1))));
    let guard = driver_watch_options(root, &options, &state).is_unchanged.unwrap();
    assert!(guard("a.rs"), "a read leaves size and time alone");
    assert!(!guard("other.rs"), "not indexed");
    std::fs::write(root.join("a.rs"), "fn a() {}\nfn b() {}\n").unwrap();
    assert!(!guard("a.rs"), "the size moved");
    std::fs::remove_file(root.join("a.rs")).unwrap();
    assert!(!guard("a.rs"), "gone");
}
