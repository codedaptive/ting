// codechi:test rit
use std::sync::Arc;

use ::shared::NodeKind;
use ::store::Store;
use crate::graph::reader::GraphReader;
use crate::graph::test_support::t_node;

use super::super::store_graph::StoreGraph;
use super::super::test_index::TestIndex;

#[test]
fn rit_pooled_readers_rotate_read_and_close() {
    let index = TestIndex::new("pool", &[t_node("A", NodeKind::Function)], &[], &[]);
    let path = index.folder().join(::store::location::DATABASE_FILENAME);
    let open = || Store::open_reader(&path).unwrap();
    let graph = StoreGraph::from_stores(Arc::new(open()), vec![Arc::new(open())]);
    for slot in [0, 1, 0, 1] {
        assert!(
            std::ptr::eq(graph.store(), &*graph.readers[slot]),
            "slot {slot}"
        );
    }
    for id in ["A", "A"] {
        assert_eq!(graph.node_by_id(id).unwrap().id, id);
    }
    graph.close().unwrap();
    assert!(StoreGraph::open(&path).is_ok());
}

#[test]
fn rit_two_graphs_over_one_store_read_the_same_answers() {
    let index = TestIndex::new(
        "shared",
        &[t_node("A", NodeKind::Function), t_node("B", NodeKind::Function)],
        &[],
        &[],
    );
    let path = index.folder().join(::store::location::DATABASE_FILENAME);
    let shared = Arc::new(Store::open_reader(&path).unwrap());
    let first = StoreGraph::from_stores(Arc::clone(&shared), vec![]);
    let second = StoreGraph::from_stores(shared, vec![]);
    assert!(std::ptr::eq(first.store(), second.store()));
    for id in ["A", "B"] {
        assert_eq!(first.node_by_id(id).unwrap().id, id);
        assert_eq!(second.node_by_id(id).unwrap().id, id);
    }
}
