// codechi:test zit
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use rusqlite::Connection;
use shared::{Language, NodeKind};
use store::identity::{graph_identity, GraphIdentityFields, IdentityRecord, RecordedIdentity};
use store::layer_file::LayerFileReads;
use store::location::{graph_file_path, is_initialized_in, status_is_initialized_in};
use store::{CountReads, FileWrites, GraphCounts, LayerOrigin, LayeredStore, StateRead, Store, StoreBatch, StoreError};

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
fn relabel_status_view_while_every_file_is_exclusively_locked() {
    let dir = TempDir::new("status-relabel-locked");
    let (ids, paths, layers, view) = crate::graph_identity::relabel_fixture(&dir, 3, true);
    let writers: Vec<_> = paths.iter().map(|path| {
        let writer = Connection::open(path).unwrap();
        writer.execute_batch("PRAGMA journal_mode=DELETE").unwrap();
        writer
    }).collect();
    for (index, writer) in writers.iter().enumerate() {
        writer.execute_batch("BEGIN EXCLUSIVE").unwrap();
        let error = if index == 3 { view.counts().unwrap_err() } else { layers[index].counts().unwrap_err() };
        assert!(error.is_busy(), "file {index}: {error:?}");
        writer.execute_batch("ROLLBACK").unwrap();
    }
    for writer in &writers {
        writer.execute_batch("BEGIN EXCLUSIVE").unwrap();
    }
    let view = view.relabel(vec!["root-new".into(), "middle-new".into(), "near-new".into()]).unwrap();
    for writer in &writers {
        writer.execute_batch("ROLLBACK").unwrap();
    }
    assert_eq!(crate::graph_identity::relabel_origins(&view), vec![
        Some(LayerOrigin::Graph { branch: "own".into(), identity: ids[3].clone() }),
        Some(LayerOrigin::Graph { branch: "near-new".into(), identity: ids[2].clone() }),
        Some(LayerOrigin::Graph { branch: "middle-new".into(), identity: ids[1].clone() }),
        Some(LayerOrigin::Graph { branch: "root-new".into(), identity: ids[0].clone() }),
    ]);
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
fn status_is_initialized_in_reports_busy_even_with_a_warm_memo() {
    for warm in [false, true] {
        let dir = TempDir::new("status-initialized");
        let root = dir.join("project");
        let path = root.join("custom").join("ccting.db");
        drop(Store::open_writer(&path).unwrap());
        let writer = Connection::open(&path).unwrap();
        writer.execute_batch("PRAGMA journal_mode=DELETE").unwrap();
        if warm {
            assert!(is_initialized_in(&root, Some("custom")));
            assert!(status_is_initialized_in(&root, Some("custom")).unwrap());
        }
        writer.execute_batch("BEGIN EXCLUSIVE").unwrap();
        let error = status_is_initialized_in(&root, Some("custom")).unwrap_err();
        assert!(error.is_busy(), "warm={warm}: {error:?}");
        writer.execute_batch("ROLLBACK").unwrap();
        assert!(status_is_initialized_in(&root, Some("custom")).unwrap(), "warm={warm}");
        assert!(!status_is_initialized_in(&root, Some("absent")).unwrap(), "warm={warm}");
    }
}

#[test]
fn status_needs_rebuild_reports_busy_and_the_free_version() {
    for (version, expected) in [(11, true), (::store::schema::STORE_SCHEMA_VERSION, false)] {
        let dir = TempDir::new("status-rebuild");
        let path = dir.index();
        drop(Store::open_writer(&path).unwrap());
        let writer = Connection::open(&path).unwrap();
        writer.execute_batch("PRAGMA journal_mode=DELETE").unwrap();
        assert_eq!(writer.execute(
            "UPDATE _storagekit_migrations SET version = ?1 WHERE kit_id = 'tessera.store'",
            [version],
        ).unwrap(), 1);
        assert_eq!(Store::status_needs_rebuild(&path).unwrap(), expected, "version={version}");
        writer.execute_batch("BEGIN EXCLUSIVE").unwrap();
        let error = Store::status_needs_rebuild(&path).unwrap_err();
        assert!(error.is_busy(), "version={version}: {error:?}");
        writer.execute_batch("ROLLBACK").unwrap();
        assert_eq!(Store::status_needs_rebuild(&path).unwrap(), expected, "version={version}");
    }
}

fn prepared_status_graph(dir: &TempDir, layered: bool) -> (String, GraphIdentityFields) {
    let fields = GraphIdentityFields {
        store_format: ::store::schema::STORE_SCHEMA_VERSION,
        extraction_version: 28,
        repository: "repo".into(),
        commit: "commit".into(),
        scope_digest: "scope".into(),
        parent: Some("parent".into()),
        outside_inputs_digest: "outside".into(),
    };
    let id = graph_identity(&fields);
    let path = graph_file_path(&dir.join("state"), &id);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    if layered {
        let base = Store::open_writer(&dir.index()).unwrap();
        write_file(&base, "base");
        let graph = LayeredStore::create(&path, Box::new(base)).unwrap();
        write_file(&graph, "overlay");
        graph.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields.clone()), 1).unwrap();
    } else {
        let graph = Store::open_writer(&path).unwrap();
        write_file(&graph, "graph");
        graph.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields.clone()), 1).unwrap();
    }
    (id, fields)
}

#[test]
fn status_graph_reader_reports_busy_and_reads_the_graph_when_free() {
    let dir = TempDir::new("status-graph");
    let state = dir.join("state");
    let (id, fields) = prepared_status_graph(&dir, false);
    let path = graph_file_path(&state, &id);
    let writer = Connection::open(&path).unwrap();
    writer.execute_batch("PRAGMA journal_mode=DELETE; BEGIN EXCLUSIVE").unwrap();
    let error = Store::open_status_graph_reader(&state, &id, "main").err().unwrap();
    assert!(error.is_busy(), "{error:?}");
    writer.execute_batch("ROLLBACK").unwrap();
    let reader = Store::open_status_graph_reader(&state, &id, "main").unwrap();
    assert_eq!(reader.counts().unwrap().nodes, 2);
    assert_eq!(reader.recorded_identity().unwrap(), Some(RecordedIdentity::Graph { identity: id.clone(), fields }));
    let StateRead::Read { states, .. } = reader.read_one_state(|_| Ok(())).unwrap() else { panic!("unsettled graph") };
    assert_eq!(states[0].origin, Some(LayerOrigin::Graph { branch: "main".into(), identity: id }));
}

#[test]
fn layered_status_graph_reader_reports_busy_and_reads_the_stack_when_free() {
    let dir = TempDir::new("status-layered-graph");
    let state = dir.join("state");
    let (id, fields) = prepared_status_graph(&dir, true);
    let path = graph_file_path(&state, &id);
    let base = Store::open_status_reader(&dir.index()).unwrap();
    let writer = Connection::open(&path).unwrap();
    writer.execute_batch("PRAGMA journal_mode=DELETE; BEGIN EXCLUSIVE").unwrap();
    let error = LayeredStore::open_status_graph_reader(&state, &id, "main", Box::new(base)).err().unwrap();
    assert!(error.is_busy(), "{error:?}");
    writer.execute_batch("ROLLBACK").unwrap();
    let base = Store::open_status_reader(&dir.index()).unwrap();
    let reader = LayeredStore::open_status_graph_reader(&state, &id, "main", Box::new(base)).unwrap();
    assert_eq!(reader.counts().unwrap().nodes, 4);
    assert_eq!(LayerFileReads::layer_identity(&reader).unwrap().recorded, Some(RecordedIdentity::Graph { identity: id.clone(), fields }));
    let StateRead::Read { states, .. } = reader.read_one_state(|_| Ok(())).unwrap() else { panic!("unsettled graph") };
    assert_eq!(states[0].origin, Some(LayerOrigin::Graph { branch: "main".into(), identity: id }));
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
