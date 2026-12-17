// codechi:test zut
use persistence_kit::SchemaOperation;
use rusqlite::Connection;

use super::search_counts_migration::search_counts_migration;

fn flag_after_step(nodes: usize) -> Option<String> {
    let migration = search_counts_migration();
    let [SchemaOperation::Custom { sqlite: Some(sql), .. }] = migration.operations.as_slice() else {
        panic!("one Custom SQL step expected");
    };
    let raw = Connection::open_in_memory().unwrap();
    raw.execute_batch("CREATE TABLE project_metadata (key TEXT PRIMARY KEY, value TEXT, updated_at INTEGER); CREATE TABLE nodes (id TEXT);").unwrap();
    for n in 0..nodes {
        raw.execute("INSERT INTO nodes (id) VALUES (?1)", [n.to_string()]).unwrap();
    }
    raw.execute_batch(sql).unwrap();
    raw.query_row("SELECT value FROM project_metadata WHERE key = 'search_counts_pending'", [], |r| r.get(0)).ok()
}

#[test]
fn steps_from_version_two_to_three() {
    let migration = search_counts_migration();
    assert_eq!((migration.from_version, migration.to_version), (2, 3));
}

#[test]
fn flags_an_index_with_nodes() {
    assert_eq!(flag_after_step(2).as_deref(), Some("1"));
}

#[test]
fn leaves_an_index_without_nodes_unflagged() {
    assert_eq!(flag_after_step(0), None);
}
