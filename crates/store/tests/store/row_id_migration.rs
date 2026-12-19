// codechi:test zit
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
fn u1_fresh_writer_has_current_version_column_and_unique_index() {
    let dir = TempDir::new("row-id-fresh");
    let writer = Store::open_writer(&dir.index()).unwrap();
    assert_eq!(writer.schema_version().unwrap(), 12);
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
