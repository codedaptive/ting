use watcher_bursts::ChangeSet;
use watch_sync_store::sync_with_store;
use watch_sync_errors::WatchSyncError;
use ::source_files::build_scope_ignore;
use ::shared_model::ScanConfig;
use store_handle::Store;
use shared::test_support::TempDir;
use index_types::IndexOptions;
use index_search::NoSearchSink;

#[test]
fn syncs_the_named_paths_with_the_given_scope_and_a_rescan_whole() {
    let root = &TempDir::new("sync-with-store").path;
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let store = Store::open_writer(&root.join("index.db")).unwrap();
    let options = IndexOptions::default();
    let initial = sync_with_store(root, &store, &rescan(), &options, None, &mut NoSearchSink).unwrap();
    assert_eq!(initial.added, ["a.rs"]);
    std::fs::write(root.join("a.rs"), "pub fn a() {}\npub fn a2() {}\n").unwrap();
    std::fs::write(root.join("b.rs"), "pub fn b() {}\n").unwrap();
    let scope = build_scope_ignore(root, &ScanConfig::default(), None);
    let named = sync_with_store(root, &store, &changed(&["a.rs"]), &options, Some(&scope), &mut NoSearchSink).unwrap();
    assert_eq!(named.modified, ["a.rs"]);
    assert!(store.nodes_by_file("a.rs").unwrap().iter().any(|node| node.name == "a2"));
    assert!(store.file_by_path("b.rs").unwrap().is_none());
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

#[test]
fn mixed_changes_replace_only_the_named_rows() {
    let root = &TempDir::new("sync-mixed").path;
    let store = Store::open_writer(&root.join("index.db")).unwrap();
    let options = IndexOptions::default();
    for file in ["edit", "delete", "unnamed"] {
        std::fs::write(root.join(format!("{file}.rs")), "pub fn original() {}\n").unwrap();
    }
    sync_with_store(root, &store, &rescan(), &options, None, &mut NoSearchSink).unwrap();
    for file in ["delete.rs", "unnamed.rs"] {
        assert!(store.file_by_path(file).unwrap().is_some());
        std::fs::remove_file(root.join(file)).unwrap();
    }
    std::fs::write(root.join("edit.rs"), "pub fn replacement() {}\n").unwrap();
    std::fs::write(root.join("add.rs"), "pub fn added() {}\n").unwrap();
    let changes = ChangeSet {
        added: vec!["add.rs".into()],
        changed: vec!["edit.rs".into()],
        removed: vec!["delete.rs".into()],
        ..Default::default()
    };
    let result = sync_with_store(root, &store, &changes, &options, None, &mut NoSearchSink).unwrap();
    assert_eq!(result.added, ["add.rs"]);
    assert_eq!(result.modified, ["edit.rs"]);
    assert_eq!(result.removed, ["delete.rs"]);
    let edited = store.nodes_by_file("edit.rs").unwrap();
    assert!(edited.iter().any(|n| n.name == "replacement"));
    assert!(edited.iter().all(|n| n.name != "original"));
    assert!(store.nodes_by_file("add.rs").unwrap().iter().any(|n| n.name == "added"));
    assert!(store.nodes_by_file("delete.rs").unwrap().is_empty());
    assert!(store.file_by_path("delete.rs").unwrap().is_none());
    assert!(store.file_by_path("unnamed.rs").unwrap().is_some());
}
