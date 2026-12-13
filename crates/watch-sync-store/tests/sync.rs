use watcher_bursts::ChangeSet;
use watch_sync_store::sync_with_store;
use watch_sync_errors::WatchSyncError;
use ::source_files::build_scope_ignore;
use ::source_model::ScanConfig;
use ::store::Store;
use shared::test_support::TempDir;
use ::index::index_repo;
use ::index::IndexOptions;
use ::index::NoSearchSink;

#[test]
fn syncs_the_named_paths_with_the_given_scope_and_a_rescan_whole() {
    let root = &TempDir::new("sync-with-store").path;
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let store = Store::open_writer(&root.join("index.db")).unwrap();
    index_repo(root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    std::fs::write(root.join("a.rs"), "pub fn a() {}\npub fn a2() {}\n").unwrap();
    let scope = build_scope_ignore(root, &ScanConfig::default(), None);
    let options = IndexOptions::default();
    let named = sync_with_store(root, &store, &changed(&["a.rs"]), &options, Some(&scope), &mut NoSearchSink).unwrap();
    assert_eq!(named.modified, ["a.rs"]);
    std::fs::write(root.join("b.rs"), "pub fn b() {}\n").unwrap();
    let whole = sync_with_store(root, &store, &rescan(), &options, None, &mut NoSearchSink).unwrap();
    assert_eq!(whole.added, ["b.rs"]);
}

#[test]
fn a_store_error_comes_back_classified() {
    let root = &TempDir::new("sync-with-store-error").path;
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let path = root.join("index.db");
    drop(Store::open_writer(&path).unwrap());
    let reader = Store::open_reader(&path).unwrap();
    let error = sync_with_store(root, &reader, &changed(&["a.rs"]), &IndexOptions::default(), None, &mut NoSearchSink);
    assert!(matches!(error, Err(WatchSyncError::Failed(_))), "a write to a reader is a failure, not contention: {error:?}");
}

/// A change set naming `paths` as changed.
fn changed(paths: &[&str]) -> ChangeSet {
    ChangeSet { changed: paths.iter().map(|p| p.to_string()).collect(), ..ChangeSet::default() }
}

/// A change set asking for a rescan.
fn rescan() -> ChangeSet {
    ChangeSet { full_rescan: true, ..ChangeSet::default() }
}
