// codechi:test zit
//! The declared node row id, across migration and subsequent store writes.

use std::path::Path;

use persistence_kit::{BackendConfiguration, EstateConfiguration, IndexDeclaration, RowKey, SqliteStorage, Storage};
use rusqlite::Connection;
use store::{Store, StoreBatch};

use crate::rows::node;
use crate::temp_dir::TempDir;

fn assert_column_and_index(raw: &Connection) {
    let column: (String, i64) = raw.query_row(
        "SELECT type, \"notnull\" FROM pragma_table_info('nodes') WHERE name='row_id'",
        [], |r| Ok((r.get(0)?, r.get(1)?)),
    ).unwrap_or_default();
    assert_eq!(column, ("INTEGER".into(), 0), "row_id must be a nullable INTEGER");
    let index: i64 = raw.query_row(
        "SELECT count(*) FROM pragma_index_list('nodes') WHERE name='idx_nodes_row_id' AND \"unique\"=1",
        [], |r| r.get(0),
    ).unwrap();
    assert_eq!(index, 1, "the row_id index must be unique");
    let column: String = raw.query_row("SELECT name FROM pragma_index_info('idx_nodes_row_id')", [], |r| r.get(0)).unwrap();
    assert_eq!(column, "row_id");
}

fn rows(raw: &Connection) -> Vec<(String, i64, Option<i64>)> {
    raw.prepare("SELECT id, rowid, row_id FROM nodes ORDER BY rowid").unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap()
        .map(Result::unwrap).collect()
}

fn assert_ids_match(raw: &Connection) -> Vec<(String, i64, Option<i64>)> {
    assert_column_and_index(raw);
    let found = rows(raw);
    for (id, sqlite_rowid, declared_row_id) in &found {
        assert_eq!(*declared_row_id, Some(*sqlite_rowid), "node {id}");
    }
    found
}

#[test]
fn u1_v5_migration_backfills_gapped_rowids_and_adds_unique_index() {
    let dir = TempDir::new("row-id-v5");
    let path = dir.join("index.db");
    let kit = SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), BackendConfiguration::Sqlite {
        path: path.to_str().unwrap().to_string(), busy_timeout_secs: 1.0,
    })).unwrap();
    let mut schema = store::schema::store_schema();
    schema.version = 5;
    schema.tables.iter_mut().find(|table| table.name == "nodes").unwrap().columns.retain(|col| col.name != "row_id");
    schema.migrations.retain(|step| step.to_version <= 5);
    kit.open(&schema).unwrap();
    drop(kit);
    let raw = Connection::open(&path).unwrap();
    raw.execute_batch("INSERT INTO nodes (id,kind,name,name_lower,qualified_name,file_path,language,start_line,end_line,start_column,end_column,updated_at) VALUES
        ('a','function','Alpha','alpha','Alpha','a.rs','rust',1,2,0,1,1),
        ('gone','function','Gone','gone','Gone','a.rs','rust',1,2,0,1,1),
        ('c','function','Charlie','charlie','Charlie','c.rs','rust',1,2,0,1,1);
        DELETE FROM nodes WHERE id='gone';").unwrap();
    let before: Vec<(String, i64)> = raw.prepare("SELECT id, rowid FROM nodes ORDER BY rowid").unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
    assert_eq!(before, [("a".into(), 1), ("c".into(), 3)]);
    drop(raw);
    let writer = Store::open_writer(&path).unwrap();
    assert_eq!(writer.schema_version().unwrap(), 11);
    let raw = Connection::open(&path).unwrap();
    let after = assert_ids_match(&raw);
    assert_eq!(after.iter().map(|(id, sqlite, _)| (id.clone(), *sqlite)).collect::<Vec<_>>(), before);
}

fn older_file_with_nodes(path: &Path, version: i32, obsolete_index: bool) -> Vec<(String, i64)> {
    let kit = SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), BackendConfiguration::Sqlite {
        path: path.to_str().unwrap().to_string(), busy_timeout_secs: 1.0,
    })).unwrap();
    let mut schema = store::schema::store_schema();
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
    let before: Vec<(String, i64)> = raw.prepare("SELECT id, rowid FROM nodes ORDER BY rowid").unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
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
fn row_id_migration_v6_backfills_gapped_sqlite_rowids_and_creates_unique_index() {
    let dir = TempDir::new("row-id-from-v6");
    let path = dir.index();
    let before = older_file_with_nodes(&path, 6, false);
    let writer = Store::open_writer(&path).unwrap();
    assert_eq!(writer.schema_version().unwrap(), 11);
    let raw = Connection::open(&path).unwrap();
    let after = assert_ids_match(&raw);
    assert_eq!(after.iter().map(|(id, sqlite, _)| (id.clone(), *sqlite)).collect::<Vec<_>>(), before);
}

#[test]
fn row_id_migration_v5_replays_index_removal_and_row_id_backfill() {
    let dir = TempDir::new("row-id-from-v5-with-index");
    let path = dir.index();
    let before = older_file_with_nodes(&path, 5, true);
    assert_eq!(search_terms_file_index_count(&Connection::open(&path).unwrap()), 1);
    let writer = Store::open_writer(&path).unwrap();
    assert_eq!(writer.schema_version().unwrap(), 11);
    let raw = Connection::open(&path).unwrap();
    assert_eq!(search_terms_file_index_count(&raw), 0);
    let after = assert_ids_match(&raw);
    assert_eq!(after.iter().map(|(id, sqlite, _)| (id.clone(), *sqlite)).collect::<Vec<_>>(), before);
}

#[test]
fn u1_fresh_writer_has_current_version_column_and_unique_index() {
    let dir = TempDir::new("row-id-fresh");
    let writer = Store::open_writer(&dir.index()).unwrap();
    assert_eq!(writer.schema_version().unwrap(), 11);
    assert_column_and_index(&Connection::open(dir.index()).unwrap());
}

#[test]
fn u1_catalog_pages_and_file_reads_use_sqlite_row_order() {
    let dir = TempDir::new("row-id-catalog");
    let writer = Store::open_writer(&dir.index()).unwrap();
    let first_batch = [node("c", "Charlie", "a.rs", 2), node("a", "Alpha", "a.rs", 1)];
    writer.write_batch(&StoreBatch { nodes: &first_batch, ..StoreBatch::default() }).unwrap();
    let second_batch = [node("b", "Beta", "b.rs", 1)];
    writer.write_batch(&StoreBatch { nodes: &second_batch, ..StoreBatch::default() }).unwrap();
    let raw = Connection::open(dir.index()).unwrap();
    let expected: Vec<(String, i64)> = raw.prepare("SELECT id, rowid FROM nodes ORDER BY rowid").unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
    // Row order is the order written, which differs from id order (a, b, c), so only a read by row order passes.
    assert_eq!(expected, [("c".to_string(), 1), ("a".to_string(), 2), ("b".to_string(), 3)]);
    let first = writer.node_catalog_after(0, 2).unwrap();
    assert_eq!(first.iter().map(|n| (n.id.clone(), n.row_id)).collect::<Vec<_>>(), expected[..2]);
    let second = writer.node_catalog_after(expected[1].1, 2).unwrap();
    assert_eq!(second.iter().map(|n| (n.id.clone(), n.row_id)).collect::<Vec<_>>(), expected[2..]);
    assert!(writer.node_catalog_after(expected[2].1, 2).unwrap().is_empty());
    let file = writer.node_catalog_of_file("a.rs").unwrap();
    assert_eq!(file.iter().map(|n| (n.id.clone(), n.row_id)).collect::<Vec<_>>(), expected[..2]);
}

#[test]
fn u1_writes_keep_declared_ids_equal_to_sqlite_rowids() {
    let dir = TempDir::new("row-id-writes");
    let writer = Store::open_writer(&dir.index()).unwrap();
    let raw = Connection::open(dir.index()).unwrap();
    let nodes = [node("a", "Alpha", "a.rs", 1), node("b", "Beta", "b.rs", 1), node("c", "Charlie", "c.rs", 1)];
    writer.write_batch(&StoreBatch { nodes: &nodes, ..StoreBatch::default() }).unwrap();
    let initial = assert_ids_match(&raw);
    assert_eq!(initial.iter().map(|(_, id, _)| *id).collect::<Vec<_>>(), [1, 2, 3]);

    let changed = [node("a", "Changed", "a.rs", 2)];
    writer.write_batch(&StoreBatch { nodes: &changed, ..StoreBatch::default() }).unwrap();
    let updated = assert_ids_match(&raw);
    assert_eq!(updated.iter().find(|(id, _, _)| id == "a").unwrap().1, initial[0].1);

    assert_eq!(writer.delete_file_rows("c.rs").unwrap(), 1);
    let added = [node("d", "Delta", "d.rs", 1)];
    writer.write_batch(&StoreBatch { nodes: &added, ..StoreBatch::default() }).unwrap();
    let after_delete = assert_ids_match(&raw);
    assert_eq!(after_delete.iter().find(|(id, _, _)| id == "d").unwrap().1, 3);

    let rewritten = [node("a", "Rewritten", "a.rs", 3), node("e", "Echo", "a.rs", 4)];
    writer.replace_file_rows(&["a.rs"], &StoreBatch { nodes: &rewritten, ..StoreBatch::default() }).unwrap();
    let after_rewrite = assert_ids_match(&raw);
    let rewritten_a = after_rewrite.iter().find(|(id, _, _)| id == "a").unwrap().1;
    assert!(rewritten_a > initial[0].1);
    assert_eq!(after_rewrite.iter().map(|(_, id, _)| *id).collect::<Vec<_>>(), [2, 3, 4, 5]);
}
