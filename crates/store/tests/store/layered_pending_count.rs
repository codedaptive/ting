// codechi:test zit
use std::path::Path;

use rusqlite::Connection;
use store::{FileWrites, LayeredStore, Store, StoreBatch, StoreError};

use crate::rows::{file, node, reference};
use crate::temp_dir::TempDir;

fn add_pending(store: &dyn FileWrites, id: &str, count: usize) {
    let path = format!("{id}.rs");
    let nodes = [node(id, id, &path, 1)];
    let files = [file(&path, id)];
    let references: Vec<_> = (0..count)
        .map(|i| reference(id, &format!("missing_{i}"), &path))
        .collect();
    store
        .write_batch(&StoreBatch {
            nodes: &nodes,
            files: &files,
            references: &references,
            ..StoreBatch::default()
        })
        .unwrap();
}

fn pending_in_file(path: &Path) -> usize {
    let count: i64 = Connection::open(path)
        .unwrap()
        .query_row(
            "SELECT count(*) FROM unresolved_refs WHERE status = 'pending'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    usize::try_from(count).unwrap()
}

#[test]
fn zit_single_store_pending_count() {
    let dir = TempDir::new("pending-by-layer-single");
    let store = Store::open_writer(&dir.index()).unwrap();
    add_pending(&store, "single", 3);

    let counts = store.pending_references_by_layer().unwrap();
    assert_eq!(counts, vec![3]);
    assert_eq!(counts, vec![store.counts().unwrap().pending_references]);
}

#[test]
fn zit_stale_overlay_pending_counts() {
    let dir = TempDir::new("pending-by-layer-stale");
    let base = Store::open_writer(&dir.index()).unwrap();
    add_pending(&base, "base", 2);
    let overlay = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
    add_pending(&overlay, "overlay", 1);
    let handle = overlay.into_store();

    let second_writer = Store::open_writer(&dir.index()).unwrap();
    add_pending(&second_writer, "later", 1);
    assert!(matches!(handle.counts(), Err(StoreError::StaleLayer { .. })));
    assert_eq!(handle.pending_references_by_layer().unwrap(), vec![1, 3]);
}

#[test]
fn zit_current_stack_pending_counts_match_each_file() {
    let dir = TempDir::new("pending-by-layer-current");
    let base_path = dir.index();
    let overlay_path = dir.join("overlay.db");
    let base = Store::open_writer(&base_path).unwrap();
    add_pending(&base, "base", 3);
    let overlay = LayeredStore::create(&overlay_path, Box::new(base)).unwrap();
    add_pending(&overlay, "overlay", 2);
    let handle = overlay.into_store();

    let counts = handle.pending_references_by_layer().unwrap();
    assert_eq!(counts, vec![2, 3]);
    assert_eq!(counts, vec![pending_in_file(&overlay_path), pending_in_file(&base_path)]);
}

#[test]
fn zit_three_deep_pending_counts_with_stale_middle() {
    let dir = TempDir::new("pending-by-layer-middle-stale");
    let base = Store::open_writer(&dir.index()).unwrap();
    add_pending(&base, "base", 1);
    let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
    add_pending(&middle, "middle", 2);
    let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();
    add_pending(&top, "top", 3);
    let handle = top.into_store();

    let second_writer = Store::open_writer(&dir.index()).unwrap();
    add_pending(&second_writer, "later", 3);
    assert!(matches!(handle.counts(), Err(StoreError::StaleLayer { .. })));
    assert_eq!(handle.pending_references_by_layer().unwrap(), vec![3, 2, 4]);
}
