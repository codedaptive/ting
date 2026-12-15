use std::sync::{Arc, Mutex};

use watch_sync_hooks::{driver_watch_options, WatchSyncOptions};
use watch_sync_schedule::WatchSyncState;
use std::time::Duration;
use shared_model::{FileRecord, Language};
use source_memory::MemorySource;

#[test]
fn the_watchers_own_degrade_clears_the_pending_files_and_is_passed_on() {
    let root = std::path::Path::new("/tree");
    let shared = Arc::new(Mutex::new(WatchSyncState::new(Duration::from_secs(1))));
    let heard: Arc<Mutex<Vec<String>>> = Arc::default();
    let log = heard.clone();
    let mut given = WatchSyncOptions::default();
    given.watch.on_degraded = Some(Arc::new(move |reason: &str| log.lock().unwrap().push(reason.to_string())));
    let options = driver_watch_options(Arc::new(MemorySource::default()), root, &given, &shared);
    (options.on_seen.unwrap())("src/a.rs");
    assert_eq!(shared.lock().unwrap().pending_files()[0].path, "src/a.rs");
    (options.on_degraded.unwrap())("folder gone");
    assert!(shared.lock().unwrap().pending_files().is_empty(), "the degrade reason is the banner now");
    assert_eq!(*heard.lock().unwrap(), ["folder gone"]);
}

#[test]
fn the_guard_needs_both_the_switch_and_a_record_lookup() {
    let root = std::path::Path::new("/tree");
    let shared = Arc::new(Mutex::new(WatchSyncState::new(Duration::from_secs(1))));
    assert_eq!(WatchSyncOptions::default().metadata_guard, cfg!(windows));
    let lookup = Some(Arc::new(|_: &str| None) as Arc<dyn Fn(&str) -> _ + Send + Sync>);
    let on = |metadata_guard, indexed_record| WatchSyncOptions { metadata_guard, indexed_record, ..WatchSyncOptions::default() };
    assert!(driver_watch_options(Arc::new(MemorySource::default()), root, &on(true, lookup.clone()), &shared).is_unchanged.is_some());
    assert!(driver_watch_options(Arc::new(MemorySource::default()), root, &on(false, lookup), &shared).is_unchanged.is_none());
    assert!(driver_watch_options(Arc::new(MemorySource::default()), root, &on(true, None), &shared).is_unchanged.is_none());
}

#[test]
fn guard_reads_the_supplied_tree() {
    let root = std::path::Path::new("/tree");
    let mut sources = MemorySource::default();
    sources.insert(root.join("a.rs"), "text", 9);
    sources.insert(root.join("new.rs"), "text", 9);
    let options = WatchSyncOptions {
        metadata_guard: true,
        indexed_record: Some(Arc::new(|rel| (rel != "new.rs").then(|| FileRecord {
            path: rel.into(), content_hash: "h".into(), language: Language::Rust, size: 4, modified_at: 9,
            indexed_at: 1, node_count: 0, errors: None, generated: None,
        }))),
        ..Default::default()
    };
    let state = Arc::new(Mutex::new(WatchSyncState::new(Duration::from_secs(1))));
    let guard = driver_watch_options(Arc::new(sources), root, &options, &state).is_unchanged.unwrap();
    assert!(guard("a.rs"));
    assert!(!guard("new.rs"));
    assert!(!guard("gone.rs"));
}
