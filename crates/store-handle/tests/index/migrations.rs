use crate::temp_dir::TempDir;
use ::store_schema::{store_schema, STORE_SCHEMA_VERSION};
use persistence_kit::Storage;
use rusqlite::Connection;
use std::path::Path;
use store_connection::SEARCH_COUNTS_PENDING_KEY;
use store_handle::Store;
use store_kit::{kit_storage, StoreError};

const OVERLAY_TABLES: [&str; 3] = ["path_tombstones", "edge_overrides", "reference_overrides"];

/// Make a populated index without the tables and columns the later migrations add.
fn older_index(path: &Path, version: i32) -> Connection {
    let mut schema = store_schema();
    schema.version = version;
    schema.migrations.retain(|step| step.to_version <= version);
    schema.tables.retain(|table| match table.name.as_str() {
        "search_lengths" | "search_terms" => version >= 3,
        "name_segment_vocab" => false,
        name => version >= 4 || !OVERLAY_TABLES.contains(&name),
    });
    for table in &mut schema.tables {
        table.columns.retain(|column| !matches!(column.name.as_str(), "row_id" | "copy_ordinal"));
    }
    schema.indices.retain(|index| schema.tables.iter().any(|table| table.name == index.table));
    kit_storage(path, 1.0).unwrap().open(&schema).unwrap();
    let raw = Connection::open(path).unwrap();
    raw.execute_batch(
        "INSERT INTO nodes (id,kind,name,name_lower,qualified_name,file_path,language,
            start_line,end_line,start_column,end_column,docstring,updated_at)
         VALUES ('id','function','Alpha','alpha','alpha::Alpine','a.ts','typescript',1,3,0,1,'alpha alpha',1);",
    )
    .unwrap();
    raw
}

#[test]
fn zit_bm25_populated_v2_open_keeps_flag_and_fill_builds_counts() {
    let dir = TempDir::new("bm25-v2");
    let path = dir.index();
    drop(older_index(&path, 2));
    let store = Store::open_writer(&path).unwrap();
    assert_eq!(store.schema_version().unwrap(), STORE_SCHEMA_VERSION);
    assert_eq!(store.metadata(SEARCH_COUNTS_PENDING_KEY).unwrap().as_deref(), Some("1"));
    assert_eq!(store.content_revision().unwrap(), 0);
    let raw = Connection::open(&path).unwrap();
    for table in ["search_lengths", "search_terms"] {
        let count: i64 = raw.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0)).unwrap();
        assert_eq!(count, 0, "{table}");
    }

    store.fill_search_counts().unwrap();
    assert_eq!(store.metadata(SEARCH_COUNTS_PENDING_KEY).unwrap(), None);
    assert!(store.content_revision().unwrap() > 0);
    let length: i64 = raw.query_row("SELECT length FROM search_lengths WHERE node_id='id'", [], |r| r.get(0)).unwrap();
    assert_eq!(length, 6);
    let mut query = raw.prepare("SELECT term FROM search_terms WHERE node_id='id' ORDER BY term").unwrap();
    let terms = query.query_map([], |r| r.get::<_, String>(0)).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(terms, ["alpha", "alpine", "id"]);
}

#[test]
fn zit_overlay_upgrade_from_v3_preserves_rows_and_records_current_version() {
    let dir = TempDir::new("overlay-v3");
    let path = dir.index();
    older_index(&path, 3)
        .execute_batch(
            "INSERT INTO edges (source,target,kind,line,col) VALUES ('id','target','calls',1,2);
             INSERT INTO unresolved_refs (from_node_id,reference_name,reference_kind,line,col,member_tail)
                 VALUES ('id','missing','calls',3,4,'missing');
             INSERT INTO files (path,content_hash,language,size,modified_at,indexed_at)
                 VALUES ('a.ts','hash','typescript',10,1,2);
             INSERT INTO project_metadata (key,value,updated_at) VALUES ('custom','kept',1);",
        )
        .unwrap();
    let store = Store::open_writer(&path).unwrap();
    assert_eq!(store.schema_version().unwrap(), STORE_SCHEMA_VERSION);
    assert_eq!(store.metadata("custom").unwrap().as_deref(), Some("kept"));
    let raw = Connection::open(&path).unwrap();
    for table in OVERLAY_TABLES {
        let sql = "SELECT count(*) FROM sqlite_master WHERE type='table' AND name=?1";
        assert_eq!(raw.query_row(sql, [table], |r| r.get::<_, i64>(0)).unwrap(), 1, "{table}");
    }
    for (table, column, value) in [
        ("nodes", "name", "Alpha"),
        ("edges", "target", "target"),
        ("unresolved_refs", "reference_name", "missing"),
        ("files", "content_hash", "hash"),
    ] {
        let sql = format!("SELECT count(*), max({column}) FROM {table}");
        let found: (i64, String) = raw.query_row(&sql, [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!(found, (1, value.into()), "{table}");
    }
}

#[test]
fn zit_segment_vocab_v4_reader_refused_writer_migrates_without_backfill() {
    let dir = TempDir::new("segment-vocab-v4");
    let path = dir.index();
    drop(older_index(&path, 4));
    assert!(matches!(
        Store::open_reader(&path),
        Err(StoreError::SchemaVersion { found: 4, expected: STORE_SCHEMA_VERSION })
    ));
    let writer = Store::open_writer(&path).unwrap();
    assert_eq!(writer.schema_version().unwrap(), STORE_SCHEMA_VERSION);
    assert_eq!(writer.node_by_id("id").unwrap().unwrap().name, "Alpha");
    let raw = Connection::open(&path).unwrap();
    let count: i64 = raw.query_row("SELECT count(*) FROM name_segment_vocab", [], |r| r.get(0)).unwrap();
    assert_eq!(count, 0);
    drop(raw);
    writer.close().unwrap();
    Store::open_reader(&path).unwrap();
}
