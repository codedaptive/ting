// codechi:test rit
use super::watch_sync_test_support::{changed, rescan};
use super::{sync_with_store, WatchSyncError};
use ::source_files::build_scope_ignore;
use ::source_files::ScanConfig;
use ::store::Store;
use ::repo_state::git::temp_dir;
use ::index::index_repo;
use ::index::IndexOptions;
use ::index::NoSearchSink;

#[test]
fn rit_syncs_the_named_paths_with_the_given_scope_and_a_rescan_whole() {
    let root = temp_dir("sync-with-store");
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let store = Store::open_writer(&root.join("index.db")).unwrap();
    index_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    std::fs::write(root.join("a.rs"), "pub fn a() {}\npub fn a2() {}\n").unwrap();
    let scope = build_scope_ignore(&root, &ScanConfig::default(), None);
    let options = IndexOptions::default();
    let named = sync_with_store(&root, &store, &changed(&["a.rs"]), &options, Some(&scope), &mut NoSearchSink).unwrap();
    assert_eq!(named.modified, ["a.rs"]);
    std::fs::write(root.join("b.rs"), "pub fn b() {}\n").unwrap();
    let whole = sync_with_store(&root, &store, &rescan(), &options, None, &mut NoSearchSink).unwrap();
    assert_eq!(whole.added, ["b.rs"]);
}

#[test]
fn rit_a_store_error_comes_back_classified() {
    let root = temp_dir("sync-with-store-error");
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let path = root.join("index.db");
    drop(Store::open_writer(&path).unwrap());
    let reader = Store::open_reader(&path).unwrap();
    let error = sync_with_store(&root, &reader, &changed(&["a.rs"]), &IndexOptions::default(), None, &mut NoSearchSink);
    assert!(matches!(error, Err(WatchSyncError::Failed(_))), "a write to a reader is a failure, not contention: {error:?}");
}
