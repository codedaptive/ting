// codechi:test rit
//! The `search_terms` rows `Store::write_batch` stores, and the document counts read from them, across a batch that
//! rewrites a node into another file.

use std::collections::BTreeMap;

use rusqlite::{Connection, OpenFlags};
use shared::Node;
use store::{Store, StoreBatch};

use crate::rows::search_node;
use crate::temp_dir::TempDir;

fn initial_nodes() -> Vec<Node> {
    vec![
        search_node("z1", "zebra", "a.rs"),
        search_node("a2", "apple", "b.rs"),
        search_node("m3", "mango", "a.rs"),
    ]
}

fn read_only(dir: &TempDir) -> Connection {
    Connection::open_with_flags(dir.index(), OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap()
}

/// Every `search_terms` row as `(term, file_path, node_id)`, sorted, so the check is on which rows are stored, not
/// on the order they were inserted in.
fn stored_terms(db: &Connection) -> Vec<(String, String, String)> {
    db.prepare("SELECT term, file_path, node_id FROM search_terms ORDER BY term, file_path, node_id")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn literals(rows: &[(&str, &str, &str)]) -> Vec<(String, String, String)> {
    rows.iter().map(|(a, b, c)| (a.to_string(), b.to_string(), c.to_string())).collect()
}

#[test]
fn search_terms_hold_one_row_per_distinct_token_of_each_node() {
    let dir = TempDir::new("search-terms-first-rows");
    let store = Store::open_writer(&dir.index()).unwrap();
    store.fill_search_counts().unwrap();
    store.write_batch(&StoreBatch { nodes: &initial_nodes(), ..Default::default() }).unwrap();
    let db = read_only(&dir);
    assert_eq!(stored_terms(&db), literals(&[
        ("a2", "b.rs", "a2"),
        ("apple", "b.rs", "a2"),
        ("common", "a.rs", "m3"),
        ("common", "a.rs", "z1"),
        ("common", "b.rs", "a2"),
        ("m3", "a.rs", "m3"),
        ("mango", "a.rs", "m3"),
        ("z1", "a.rs", "z1"),
        ("zebra", "a.rs", "z1"),
    ]));
}

#[test]
fn search_terms_rewrite_batch_replaces_the_nodes_rows_and_counts_stay_correct() {
    let dir = TempDir::new("search-terms-rewrite-rows");
    let store = Store::open_writer(&dir.index()).unwrap();
    store.fill_search_counts().unwrap();
    store.write_batch(&StoreBatch { nodes: &initial_nodes(), ..Default::default() }).unwrap();
    let db = read_only(&dir);
    let next = [search_node("z1", "berry", "b.rs"), search_node("b4", "apple", "a.rs")];
    store.write_batch(&StoreBatch { nodes: &next, ..Default::default() }).unwrap();

    let terms = ["apple", "berry", "common", "zebra"];
    let prefixes = ["", "a", "b", "ma", "z"];
    let map = |pairs: &[(&str, u64)]| -> BTreeMap<String, u64> {
        pairs.iter().map(|(key, value)| (key.to_string(), *value)).collect()
    };
    assert_eq!(store.term_document_counts(&terms, &[]).unwrap(), map(&[("apple", 2), ("berry", 1), ("common", 4), ("zebra", 0)]));
    assert_eq!(store.term_document_counts(&terms, &["b.rs"]).unwrap(), map(&[("apple", 1), ("berry", 0), ("common", 2), ("zebra", 0)]));
    assert_eq!(store.prefix_document_counts(&prefixes, &[]).unwrap(), map(&[("", 4), ("a", 2), ("b", 2), ("ma", 1), ("z", 1)]));
    assert_eq!(store.prefix_document_counts(&prefixes, &["b.rs"]).unwrap(), map(&[("", 2), ("a", 1), ("b", 1), ("ma", 1), ("z", 0)]));

    // `z1`'s rows from batch 1 (`z1`, `zebra`, `common` in a.rs) are gone; its batch 2 rows are in b.rs.
    assert_eq!(stored_terms(&db), literals(&[
        ("a2", "b.rs", "a2"),
        ("apple", "a.rs", "b4"),
        ("apple", "b.rs", "a2"),
        ("b4", "a.rs", "b4"),
        ("berry", "b.rs", "z1"),
        ("common", "a.rs", "b4"),
        ("common", "a.rs", "m3"),
        ("common", "b.rs", "a2"),
        ("common", "b.rs", "z1"),
        ("m3", "a.rs", "m3"),
        ("mango", "a.rs", "m3"),
        ("z1", "b.rs", "z1"),
    ]));
}
