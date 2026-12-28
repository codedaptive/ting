// codechi:test zit
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use rusqlite::Connection;
use shared::{Language, NodeKind};
use store::{CountReads, FileWrites, GraphCounts, LayeredStore, StateRead, Store, StoreBatch, StoreError};

use crate::rows::{file, node};
use crate::temp_dir::TempDir;

fn write_file(store: &dyn FileWrites, id: &str) {
    let path = format!("{id}.rs");
    store
        .write_batch(&StoreBatch {
            files: &[file(&path, id)],
            nodes: &[node(id, id, &path, 1), node(&format!("{id}_next"), "next", &path, 6)],
            ..StoreBatch::default()
        })
        .unwrap();
}

fn uncommitted_delete(path: &Path) -> Connection {
    let writer = Connection::open(path).unwrap();
    writer.execute_batch("BEGIN IMMEDIATE").unwrap();
    assert_eq!(writer.execute("DELETE FROM nodes", []).unwrap(), 2);
    writer
}

#[test]
fn status_reader_opens_and_answers_the_committed_state_while_a_writer_holds_an_open_write_transaction() {
    let dir = TempDir::new("status-committed");
    let path = dir.index();
    let store = Store::open_writer(&path).unwrap();
    write_file(&store, "base");
    store.set_metadata("branch", "main", 3).unwrap();
    drop(store);
    let writer = uncommitted_delete(&path);
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let reader = Store::open_status_reader(&path).unwrap();
        tx.send((
            reader.counts().expect("counts"),
            reader.node_kind_counts().expect("node_kind_counts"),
            reader.file_language_counts().expect("file_language_counts"),
            reader.parsed_file_counts().expect("parsed_file_counts"),
            reader.last_indexed_at().expect("last_indexed_at"),
            reader.metadata("branch").expect("metadata"),
            reader.read_one_state(Store::counts).expect("read_one_state"),
        ))
        .unwrap();
    });
    let (counts, kinds, languages, parsed, indexed, branch, state) =
        rx.recv_timeout(Duration::from_secs(2)).unwrap();
    let expected = GraphCounts {
        nodes: 2,
        edges: 0,
        files: 1,
        pending_references: 0,
    };
    assert_eq!(counts, expected);
    assert_eq!(kinds, [(NodeKind::Method, 2)]);
    assert_eq!(languages, [(Language::Rust, 1)]);
    assert_eq!(parsed, [(Language::Rust, 1, 1)]);
    assert_eq!(indexed, Some(6));
    assert_eq!(branch.as_deref(), Some("main"));
    assert!(matches!(state, StateRead::Read { value, .. } if value == expected));
    writer.execute_batch("ROLLBACK").unwrap();
}

#[test]
fn status_readers_report_busy_for_an_exclusive_writer() {
    for case in ["store", "layered"] {
        let dir = TempDir::new("status-exclusive");
        let base_path = dir.index();
        let overlay_path = dir.join("overlay.db");
        let base = Store::open_writer(&base_path).unwrap();
        write_file(&base, "base");
        if case == "layered" {
            let overlay = LayeredStore::create(&overlay_path, Box::new(base)).unwrap();
            write_file(&overlay, "overlay");
            drop(overlay);
        } else {
            drop(base);
        }
        let base = if case == "layered" {
            Some(Store::open_status_reader(&base_path).unwrap())
        } else {
            None
        };
        let path = if case == "layered" { &overlay_path } else { &base_path };
        let writer = Connection::open(path).unwrap();
        writer.execute_batch("PRAGMA journal_mode=DELETE; BEGIN EXCLUSIVE").unwrap();
        let error = match base {
            Some(base) => LayeredStore::open_status_reader(path, Box::new(base)).err().unwrap(),
            None => Store::open_status_reader(path).err().unwrap(),
        };
        assert!(error.is_busy(), "{case}: {error:?}");
    }
}

#[test]
fn status_reader_never_switches_the_journal_mode() {
    let dir = TempDir::new("status-rollback");
    let path = dir.index();
    write_file(&Store::open_writer(&path).unwrap(), "base");
    Connection::open(&path)
        .unwrap()
        .execute_batch("PRAGMA journal_mode=DELETE")
        .unwrap();
    let reader = Store::open_status_reader(&path).unwrap();
    assert_eq!(reader.counts().unwrap().nodes, 2);
    drop(reader);
    let mode: String = Connection::open(&path)
        .unwrap()
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .unwrap();
    assert_eq!(mode, "delete");
}

#[test]
fn status_reader_refuses_what_a_reader_refuses() {
    let dir = TempDir::new("status-refusals");
    let missing = dir.join("missing.db");
    let overlay = dir.join("overlay.db");
    let base = Store::open_writer(&dir.index()).unwrap();
    drop(LayeredStore::create(&overlay, Box::new(base)).unwrap());
    assert!(matches!(
        Store::open_status_reader(&missing),
        Err(StoreError::NoIndex { path }) if path == missing
    ));
    assert!(!missing.exists());
    assert!(matches!(
        Store::open_status_reader(&overlay),
        Err(StoreError::OverlayNeedsBase { path }) if path == overlay
    ));
    let reader = Store::open_status_reader(&dir.index()).unwrap();
    assert!(matches!(
        reader.write_batch(&StoreBatch {
            files: &[file("new.rs", "new")],
            ..StoreBatch::default()
        }),
        Err(StoreError::ReadOnly)
    ));
}

#[test]
fn layered_status_reader_answers_the_committed_stack_while_the_overlay_writer_holds_a_transaction() {
    let dir = TempDir::new("status-overlay");
    let base_path = dir.index();
    let overlay_path = dir.join("overlay.db");
    let base = Store::open_writer(&base_path).unwrap();
    write_file(&base, "base");
    let overlay = LayeredStore::create(&overlay_path, Box::new(base)).unwrap();
    write_file(&overlay, "overlay");
    drop(overlay);
    let base = Store::open_reader(&base_path).unwrap();
    let expected = LayeredStore::open_reader(&overlay_path, Box::new(base))
        .unwrap()
        .counts()
        .unwrap();
    assert_eq!(expected.nodes, 4);
    let writer = uncommitted_delete(&overlay_path);
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let base = Store::open_status_reader(&base_path).unwrap();
        let reader = LayeredStore::open_status_reader(&overlay_path, Box::new(base)).unwrap();
        tx.send((
            reader.counts().expect("counts"),
            reader.read_one_state(|s| s.counts()).expect("read_one_state"),
        ))
        .unwrap();
    });
    let (counts, state) = rx.recv_timeout(Duration::from_secs(2)).unwrap();
    assert_eq!(counts, expected);
    assert!(matches!(state, StateRead::Read { value, .. } if value == expected));
    writer.execute_batch("ROLLBACK").unwrap();
}
