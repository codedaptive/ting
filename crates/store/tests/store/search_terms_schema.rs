// codechi:test zit
use std::collections::BTreeMap;
use std::path::Path;

use rusqlite::{Connection, OpenFlags};
use store::{Store, StoreBatch};

use crate::rows::search_node;
use crate::temp_dir::TempDir;

fn counts(pairs: &[(&str, u64)]) -> BTreeMap<String, u64> {
    pairs.iter().map(|(term, count)| (term.to_string(), *count)).collect()
}

fn index_names(path: &Path) -> Vec<String> {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let mut query = db.prepare("SELECT name FROM sqlite_master WHERE type='index' AND tbl_name='search_terms' ORDER BY name").unwrap();
    query.query_map([], |row| row.get(0)).unwrap().collect::<Result<_, _>>().unwrap()
}

#[test]
fn search_terms_schema_fresh_store_has_current_indexes() {
    let dir = TempDir::new("search-schema-fresh");
    let store = Store::open_writer(&dir.index()).unwrap();
    let names = index_names(&dir.index());
    assert!(names.iter().any(|name| name == "idx_search_terms_term"));
    let db = Connection::open_with_flags(dir.index(), OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let mut index = db.prepare("SELECT name FROM pragma_index_info('idx_search_terms_term') ORDER BY seqno").unwrap();
    let columns: Vec<String> = index.query_map([], |row| row.get(0)).unwrap().collect::<Result<_, _>>().unwrap();
    assert_eq!(columns, ["term", "file_path"]);
    let mut primary = db.prepare("SELECT name FROM pragma_table_info('search_terms') WHERE pk > 0 ORDER BY pk").unwrap();
    let columns: Vec<String> = primary.query_map([], |row| row.get(0)).unwrap().collect::<Result<_, _>>().unwrap();
    assert_eq!(columns, ["node_id", "term"]);
    assert!(!names.iter().any(|name| name == "idx_search_terms_file"), "obsolete file index: {names:?}");
    assert_eq!(store.schema_version().unwrap(), 12);
}

#[test]
fn search_terms_schema_delete_after_node_moves_between_files() {
    let dir = TempDir::new("search-schema-move");
    let store = Store::open_writer(&dir.index()).unwrap();
    store.fill_search_counts().unwrap();
    let initial = [search_node("x", "apple", "a.rs"), search_node("y", "pear", "b.rs")];
    store.write_batch(&StoreBatch { nodes: &initial, ..Default::default() }).unwrap();
    let moved = [search_node("x", "berry", "b.rs")];
    store.write_batch(&StoreBatch { nodes: &moved, ..Default::default() }).unwrap();
    store.delete_file_rows("a.rs").unwrap();
    let terms = ["apple", "berry", "pear", "common"];
    assert_eq!(store.term_document_counts(&terms, &[]).unwrap(), counts(&[("apple", 0), ("berry", 1), ("pear", 1), ("common", 2)]));
    assert_eq!(store.prefix_document_counts(&["b", "p", "com"], &[]).unwrap(), counts(&[("b", 1), ("p", 1), ("com", 2)]));
    store.delete_file_rows("b.rs").unwrap();
    assert_eq!(store.term_document_counts(&terms, &[]).unwrap(), counts(&[("apple", 0), ("berry", 0), ("pear", 0), ("common", 0)]));
    assert_eq!(store.prefix_document_counts(&["b", "p", "com"], &[]).unwrap(), counts(&[("b", 0), ("p", 0), ("com", 0)]));
}

#[test]
fn search_terms_schema_replace_file_preserves_other_counts() {
    let dir = TempDir::new("search-schema-replace");
    let store = Store::open_writer(&dir.index()).unwrap();
    store.fill_search_counts().unwrap();
    let initial = [search_node("x", "apple", "a.rs"), search_node("y", "pear", "b.rs")];
    store.write_batch(&StoreBatch { nodes: &initial, ..Default::default() }).unwrap();
    let replacement = [search_node("z", "berry", "a.rs")];
    store.replace_file_rows(&["a.rs"], &StoreBatch { nodes: &replacement, ..Default::default() }).unwrap();
    assert_eq!(store.term_document_counts(&["apple", "berry", "pear", "common"], &[]).unwrap(), counts(&[("apple", 0), ("berry", 1), ("pear", 1), ("common", 2)]));
    assert_eq!(store.prefix_document_counts(&["a", "b", "p", "com"], &[]).unwrap(), counts(&[("a", 0), ("b", 1), ("p", 1), ("com", 2)]));
}
