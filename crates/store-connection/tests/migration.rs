//! The declared node row id, across migration and subsequent store writes.

use std::path::Path;

use persistence_kit::{BackendConfiguration, EstateConfiguration, IndexDeclaration, RowKey, SqliteStorage, Storage};
use rusqlite::Connection;
use shared::test_support::TempDir;
use store_connection::Database;
fn assert_column_and_index(raw: &Connection) {
    let column: (String, i64) = raw
        .query_row("SELECT type, \"notnull\" FROM pragma_table_info('nodes') WHERE name='row_id'", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap_or_default();
    assert_eq!(column, ("INTEGER".into(), 0), "row_id must be a nullable INTEGER");
    let index: i64 = raw
        .query_row(
            "SELECT count(*) FROM pragma_index_list('nodes') WHERE name='idx_nodes_row_id' AND \"unique\"=1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(index, 1, "the row_id index must be unique");
    let column: String =
        raw.query_row("SELECT name FROM pragma_index_info('idx_nodes_row_id')", [], |r| r.get(0)).unwrap();
    assert_eq!(column, "row_id");
}

fn rows(raw: &Connection) -> Vec<(String, i64, Option<i64>)> {
    raw.prepare("SELECT id, rowid, row_id FROM nodes ORDER BY rowid")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn assert_ids_match(raw: &Connection) -> Vec<(String, i64, Option<i64>)> {
    assert_column_and_index(raw);
    let found = rows(raw);
    for (id, sqlite_rowid, declared_row_id) in &found {
        assert_eq!(*declared_row_id, Some(*sqlite_rowid), "node {id}");
    }
    found
}
fn older_file_with_nodes(path: &Path, version: i32, obsolete_index: bool) -> Vec<(String, i64)> {
    let kit = SqliteStorage::new(EstateConfiguration::new(
        RowKey::nil(),
        BackendConfiguration::Sqlite { path: path.to_str().unwrap().to_string(), busy_timeout_secs: 1.0 },
    ))
    .unwrap();
    let mut schema = store_schema::store_schema();
    schema.version = version;
    schema.tables.iter_mut().find(|table| table.name == "nodes").unwrap().columns.retain(|col| col.name != "row_id");
    schema.migrations.retain(|step| step.to_version <= version);
    if obsolete_index {
        schema.indices.push(IndexDeclaration::new("idx_search_terms_file", "search_terms", vec!["file_path".into()]));
    }
    kit.open(&schema).unwrap();
    drop(kit);
    let raw = Connection::open(path).unwrap();
    raw.execute_batch("INSERT INTO nodes (id,kind,name,name_lower,qualified_name,file_path,language,start_line,end_line,start_column,end_column,updated_at) VALUES
        ('a','function','Alpha','alpha','Alpha','a.rs','rust',1,2,0,1,1),
        ('gone','function','Gone','gone','Gone','a.rs','rust',1,2,0,1,1),
        ('c','function','Charlie','charlie','Charlie','c.rs','rust',1,2,0,1,1);
        DELETE FROM nodes WHERE id='gone';").unwrap();
    let before: Vec<(String, i64)> = raw
        .prepare("SELECT id, rowid FROM nodes ORDER BY rowid")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(before, [("a".into(), 1), ("c".into(), 3)]);
    before
}

fn search_terms_file_index_count(raw: &Connection) -> i64 {
    raw.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type='index' AND name='idx_search_terms_file' AND tbl_name='search_terms'",
        [], |r| r.get(0),
    ).unwrap()
}

#[test]
fn row_id_migration_v5_replays_index_removal_and_row_id_backfill() {
    let dir = TempDir::new("row-id-from-v5-with-index");
    let path = dir.join("index.db");
    let before = older_file_with_nodes(&path, 5, true);
    assert_eq!(search_terms_file_index_count(&Connection::open(&path).unwrap()), 1);
    let writer = Database::open_writer(&path).unwrap();
    assert_eq!(writer.schema_version().unwrap(), store_schema::STORE_SCHEMA_VERSION);
    let raw = Connection::open(&path).unwrap();
    assert_eq!(search_terms_file_index_count(&raw), 0);
    let after = assert_ids_match(&raw);
    assert_eq!(after.iter().map(|(id, sqlite, _)| (id.clone(), *sqlite)).collect::<Vec<_>>(), before);
}
