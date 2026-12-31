// codechi:test zit
//! A new index's BM25 counts while they are pending: the writer open flags a new file, a batch writes no counts,
//! the count reads refuse, and `Store::fill_search_counts` builds them; an overlay starts with its counts built.

use rusqlite::Connection;
use store::{FileWrites, LayeredStore, StatsReads, Store, StoreBatch, StoreError};

use crate::rows::search_node;
use crate::temp_dir::TempDir;

fn row_counts(path: &std::path::Path) -> (i64, i64) {
    let db = Connection::open(path).unwrap();
    let lengths = db.query_row("SELECT count(*) FROM search_lengths", [], |r| r.get(0)).unwrap();
    let terms = db.query_row("SELECT count(*) FROM search_terms", [], |r| r.get(0)).unwrap();
    (lengths, terms)
}

#[test]
fn cold_counts_new_index_is_pending() {
    let dir = TempDir::new("cold-pending");
    let store = Store::open_writer(&dir.index()).unwrap();
    assert_eq!(store.metadata("search_counts_pending").unwrap().as_deref(), Some("1"));
}

#[test]
fn cold_counts_reopening_existing_ready_index_does_not_flag_it() {
    let dir = TempDir::new("cold-existing");
    let store = Store::open_writer(&dir.index()).unwrap();
    Connection::open(dir.index()).unwrap().execute("DELETE FROM project_metadata WHERE key = 'search_counts_pending'", []).unwrap();
    drop(store);
    let store = Store::open_writer(&dir.index()).unwrap();
    assert_eq!(store.metadata("search_counts_pending").unwrap(), None);
}

#[test]
fn cold_counts_writer_reopen_does_not_fill_pending_index() {
    let dir = TempDir::new("cold-reopen");
    let store = Store::open_writer(&dir.index()).unwrap();
    let nodes = [search_node("n1", "alpha", "a.rs")];
    store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    let db = Connection::open(dir.index()).unwrap();
    db.execute_batch("DELETE FROM search_terms; DELETE FROM search_lengths;").unwrap();
    store.set_metadata("search_counts_pending", "1", 0).unwrap();
    drop(store);
    let store = Store::open_writer(&dir.index()).unwrap();
    assert_eq!(store.metadata("search_counts_pending").unwrap().as_deref(), Some("1"));
    assert_eq!(row_counts(&dir.index()), (0, 0));
}

#[test]
fn cold_counts_pending_batch_does_not_write_counts() {
    let dir = TempDir::new("cold-batch");
    let store = Store::open_writer(&dir.index()).unwrap();
    store.set_metadata("search_counts_pending", "1", 0).unwrap();
    let nodes = [search_node("n1", "alpha", "a.rs")];
    store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    assert_eq!(row_counts(&dir.index()), (0, 0));
}

#[test]
fn cold_counts_ready_rewrite_replaces_old_counts() {
    let dir = TempDir::new("cold-ready-rewrite");
    let store = Store::open_writer(&dir.index()).unwrap();
    Connection::open(dir.index()).unwrap().execute("DELETE FROM project_metadata WHERE key = 'search_counts_pending'", []).unwrap();
    let nodes = [search_node("n1", "alpha", "a.rs")];
    store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    let nodes = [search_node("n1", "beta", "b.rs")];
    store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    let counts = store.term_document_counts(&["alpha", "beta"], &[]).unwrap();
    assert_eq!(counts["alpha"], 0);
    assert_eq!(counts["beta"], 1);
    assert_eq!(row_counts(&dir.index()), (1, 3));
}

#[test]
fn cold_counts_totals_refuse_after_cold_write() {
    let dir = TempDir::new("cold-totals");
    let store = Store::open_writer(&dir.index()).unwrap();
    let nodes = [search_node("n1", "alpha", "a.rs")];
    store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    assert!(matches!(store.search_totals(&[]), Err(StoreError::Unreadable { .. })));
}

#[test]
fn cold_counts_terms_refuse_after_cold_write() {
    let dir = TempDir::new("cold-terms");
    let store = Store::open_writer(&dir.index()).unwrap();
    let nodes = [search_node("n1", "alpha", "a.rs")];
    store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    assert!(matches!(store.term_document_counts(&["alpha"], &[]), Err(StoreError::Unreadable { .. })));
}

#[test]
fn cold_counts_prefixes_refuse_after_cold_write() {
    let dir = TempDir::new("cold-prefix");
    let store = Store::open_writer(&dir.index()).unwrap();
    let nodes = [search_node("n1", "alpha", "a.rs")];
    store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    assert!(matches!(store.prefix_document_counts(&["alp"], &[]), Err(StoreError::Unreadable { .. })));
}

#[test]
fn cold_counts_fill_then_incremental_batch_updates_counts() {
    let dir = TempDir::new("cold-fill-incremental");
    let store = Store::open_writer(&dir.index()).unwrap();
    let nodes = [search_node("n1", "alpha", "a.rs")];
    store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    store.fill_search_counts().unwrap();
    assert_eq!(store.metadata("search_counts_pending").unwrap(), None);
    let nodes = [search_node("n2", "alpha", "b.rs")];
    store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    assert_eq!(store.term_document_counts(&["alpha"], &[]).unwrap()["alpha"], 2);
    assert_eq!(row_counts(&dir.index()), (2, 6));
}

#[test]
fn cold_counts_overlay_is_ready_and_counts_writes() {
    let dir = TempDir::new("cold-overlay");
    let base = Store::open_writer(&dir.index()).unwrap();
    Connection::open(dir.index()).unwrap().execute("DELETE FROM project_metadata WHERE key = 'search_counts_pending'", []).unwrap();
    let nodes = [search_node("base", "baseword", "base.rs")];
    base.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    let path = dir.join("overlay.db");
    let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
    let db = Connection::open(&path).unwrap();
    let flags: i64 = db.query_row("SELECT count(*) FROM project_metadata WHERE key = 'search_counts_pending'", [], |r| r.get(0)).unwrap();
    assert_eq!(flags, 0);
    let nodes = [search_node("overlay", "overlayword", "overlay.rs")];
    layer.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    assert_eq!(row_counts(&path), (1, 3));
    assert_eq!(layer.term_document_counts(&["baseword", "overlayword"], &[]).unwrap()["overlayword"], 1);
}
