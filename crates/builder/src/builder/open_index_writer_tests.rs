// codechi:test rit
use std::time::Duration;

use super::builder_test_support::indexed_repo;
use super::open_index_writer::{open_index_writer, take_opened_with};
use ::store::location::database_path;

#[test]
fn rit_open_index_writer_records_the_supplied_timeout_and_opens_a_working_store() {
    let root = indexed_repo("open-index-writer-repo");
    let _ = take_opened_with();
    let timeout = Duration::from_millis(123);
    let store = open_index_writer(&database_path(&root), timeout).unwrap();
    assert_eq!(take_opened_with(), [timeout]);
    assert!(take_opened_with().is_empty(), "taking the record clears it");
    assert!(store.nodes_by_file("src/a.rs").unwrap().iter().any(|node| node.name == "a"));
    store.close().unwrap();
}
