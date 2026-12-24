// codechi:test zit
use rusqlite::Connection;
use serde_json::json;
use store::{LayeredStore, Store, StoreBatch, StoreError};

use crate::rows::{call, file, node};
use crate::temp_dir::TempDir;

fn set_version(path: &std::path::Path, version: i32) {
    assert_eq!(Connection::open(path).unwrap().execute(
        "UPDATE _storagekit_migrations SET version = ?1 WHERE kit_id = ?2",
        rusqlite::params![version, store::schema::STORE_KIT_ID],
    ).unwrap(), 1);
}

#[test]
fn fresh_format_has_version_and_required_schema() {
    let dir = TempDir::new("format-15");
    let path = dir.index();
    let store = Store::open_writer(&path).unwrap();
    assert_eq!(store::schema::STORE_SCHEMA_VERSION, 15);
    assert_eq!(store.schema_version().unwrap(), 15);
    let db = Connection::open(&path).unwrap();
    let table: i64 = db.query_row("SELECT count(*) FROM sqlite_master WHERE type='table' AND name='synthesis_inputs'", [], |r| r.get(0)).unwrap();
    assert_eq!(table, 1);
    let fk: (String, String, String) = db.query_row("SELECT \"table\", \"from\", \"to\" FROM pragma_foreign_key_list('synthesis_inputs')", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap();
    assert_eq!(fk, ("files".into(), "file_path".into(), "path".into()));
    let unique: i64 = db.query_row("SELECT count(*) FROM pragma_index_list('nodes') WHERE name='idx_nodes_row_id' AND \"unique\"=1", [], |r| r.get(0)).unwrap();
    assert_eq!(unique, 1);
    let column: String = db.query_row("SELECT name FROM pragma_index_info('idx_nodes_row_id')", [], |r| r.get(0)).unwrap();
    assert_eq!(column, "row_id");
}

#[test]
fn plain_old_format_is_recreated_and_new_format_is_refused() {
    for version in [12, 14, 16] {
        let dir = TempDir::new("plain-format");
        let path = dir.index();
        let store = Store::open_writer(&path).unwrap();
        store.write_batch(&StoreBatch { files: &[file("a.rs", "hash")], ..Default::default() }).unwrap();
        drop(store);
        set_version(&path, version);
        if version < 15 {
            let reopened = Store::open_writer(&path).unwrap();
            assert_eq!(reopened.schema_version().unwrap(), 15, "version {version}");
            assert!(reopened.file_by_path("a.rs").unwrap().is_none(), "version {version}");
        } else {
            assert!(matches!(Store::open_writer(&path), Err(StoreError::SchemaVersion { found: 16, expected: 15 })));
        }
    }
}

#[test]
fn overlay_old_and_new_formats_are_refused() {
    for version in [14, 16] {
        let dir = TempDir::new("overlay-format");
        let path = dir.join("overlay.db");
        let base = Store::open_writer(&dir.index()).unwrap();
        drop(LayeredStore::create(&path, Box::new(base)).unwrap());
        set_version(&path, version);
        let base = Store::open_reader(&dir.index()).unwrap();
        assert!(matches!(LayeredStore::open(&path, Box::new(base)), Err(StoreError::SchemaVersion { found, expected: 15 }) if found == version));
        let base = Store::open_reader(&dir.index()).unwrap();
        assert!(matches!(LayeredStore::open_reader(&path, Box::new(base)), Err(StoreError::SchemaVersion { found, expected: 15 }) if found == version));
    }
}

#[test]
fn edge_reference_name_columns_and_indexes_exist() {
    let dir = TempDir::new("edge-ref-schema");
    let path = dir.index();
    let _store = Store::open_writer(&path).unwrap();
    let db = Connection::open(path).unwrap();
    let mut stmt = db.prepare("PRAGMA table_info(edges)").unwrap();
    let columns: Vec<String> = stmt.query_map([], |row| row.get(1)).unwrap().collect::<Result<_, _>>().unwrap();
    for column in ["ref_name", "ref_name_tail", "ref_member_tail"] {
        assert!(columns.iter().any(|name| name == column), "edges missing {column}");
    }
    let mut stmt = db.prepare("PRAGMA index_list(edges)").unwrap();
    let indexes: Vec<String> = stmt.query_map([], |row| row.get(1)).unwrap().collect::<Result<_, _>>().unwrap();
    for name in ["idx_edges_ref_name", "idx_edges_ref_name_tail", "idx_edges_ref_member_tail"] {
        assert!(indexes.iter().any(|index| index == name), "missing index {name}");
    }
}

#[test]
fn layer_store_reference_name_columns_warm_and_cold() {
    for cold in [false, true] {
        let dir = TempDir::new(if cold { "layer-cold" } else { "layer-warm" });
        let path = dir.index();
        let store = Store::open_writer(&path).unwrap();
        let nodes = [
            node("source", "source", "a.rs", 1),
            node("mod", "mod", "a.rs", 5),
            node("util", "util", "a.rs", 9),
            node("none", "none", "a.rs", 13),
        ];
        let mut mod_edge = call("source", "mod", Some(2));
        mod_edge.metadata = json!({"refName": "mod::run"}).as_object().cloned();
        let mut util_edge = call("source", "util", Some(3));
        util_edge.metadata = json!({"refName": "util.greet"}).as_object().cloned();
        let edges = [mod_edge, util_edge, call("source", "none", Some(4))];
        let batch = StoreBatch { nodes: &nodes, edges: &edges, ..Default::default() };
        if cold {
            store.with_cold_build(|store| store.write_cold_batch(&batch).map(|_| ())).unwrap();
        } else {
            store.write_batch(&batch).unwrap();
        }
        let db = Connection::open(path).unwrap();
        for (target, expected) in [
            ("mod", (Some("mod::run"), Some("run"), Some("mod::run"))),
            ("util", (Some("util.greet"), Some("greet"), Some("greet"))),
            ("none", (None, None, None)),
        ] {
            let actual: (Option<String>, Option<String>, Option<String>) = db.query_row(
                "SELECT ref_name, ref_name_tail, ref_member_tail FROM edges WHERE target = ?1",
                [target],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            ).unwrap();
            assert_eq!(
                (actual.0.as_deref(), actual.1.as_deref(), actual.2.as_deref()),
                expected,
                "cold={cold}, target={target}"
            );
        }
    }
}
