// codechi:test zit
use std::path::Path;

use ::index::{index_repo, read_index_status_facts, sync_repo, FrameworkChanges, IndexOptions, NoSearchSink};
use ::store::Store;

use crate::support::{temp_tree, write};

fn build(root: &Path, store: &Store, options: &IndexOptions<'_>) {
    write(root, "Cargo.toml", "[package]\nname = \"example\"\nversion = \"0.1.0\"\n");
    write(root, "src/main.rs", "fn main() {}\n");
    let result = index_repo(root, store, options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    std::fs::remove_file(root.join("Cargo.toml")).unwrap();
}

#[test]
fn zit_status_frameworks_recorded_ignores_disk_changes_until_sync() {
    let tree = temp_tree("status-frameworks-recorded-before-sync");
    let root = tree.root.join("repo");
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let options = IndexOptions { threads: 1, resolve: false, ..IndexOptions::default() };
    build(&root, &store, &options);

    let facts = read_index_status_facts(&store, &root).unwrap();
    assert_eq!(facts.frameworks_changed, None);
    assert!(!facts.reindex_recommended);
    assert_eq!(store.metadata("resolver_frameworks_now").unwrap().as_deref(), Some(r#"["rust"]"#));
}

#[test]
fn zit_status_frameworks_recorded_sync_refreshes_without_extraction() {
    let tree = temp_tree("status-frameworks-recorded-after-sync");
    let root = tree.root.join("repo");
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let options = IndexOptions { threads: 1, resolve: false, ..IndexOptions::default() };
    build(&root, &store, &options);

    let result = sync_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(result.extraction.files_discovered, 0);
    let facts = read_index_status_facts(&store, &root).unwrap();
    assert_eq!(facts.frameworks_changed, Some(FrameworkChanges { added: vec![], removed: vec!["rust".into()] }));
    assert!(facts.reindex_recommended);
    assert_eq!(store.metadata("resolver_frameworks_now").unwrap().as_deref(), Some("[]"));
}
