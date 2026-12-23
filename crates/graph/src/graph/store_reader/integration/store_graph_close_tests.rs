// codechi:test rit
use std::sync::Arc;

use ::shared::NodeKind;
use ::store::Store;
use crate::graph::reader::GraphReader;
use crate::graph::test_support::t_node;

use super::super::store_graph::StoreGraph;
use super::super::test_index::TestIndex;

#[test]
fn rit_closes_and_the_index_opens_again() {
    let index = TestIndex::new("close", &[t_node("A", NodeKind::Function)], &[], &[]);
    let path = index.folder().join(::store::location::DATABASE_FILENAME);
    let second = StoreGraph::open(&path).unwrap();
    second.close().unwrap();
    assert!(StoreGraph::open(&path).unwrap().close().is_ok());
}

#[test]
fn rit_closing_one_owner_leaves_the_other_readable_and_the_last_close_is_ok() {
    let index = TestIndex::new("shared-close", &[t_node("A", NodeKind::Function)], &[], &[]);
    let path = index.folder().join(::store::location::DATABASE_FILENAME);
    let shared = Arc::new(Store::open_reader(&path).unwrap());
    let one = StoreGraph::from_stores(Arc::clone(&shared), vec![]);
    let two = StoreGraph::from_stores(shared, vec![]);
    assert!(one.close().is_ok());
    assert_eq!(two.node_by_id("A").unwrap().id, "A");
    assert!(two.close().is_ok());
    assert!(StoreGraph::open(&path).unwrap().close().is_ok());
}
