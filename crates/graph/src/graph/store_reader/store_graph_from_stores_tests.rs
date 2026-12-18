// codechi:test rit
use ::shared::NodeKind;
use ::store::Store;
use crate::graph::reader::GraphReader;
use crate::graph::test_support::t_node;

use super::store_graph::StoreGraph;
use super::test_index::TestIndex;

#[test]
fn rit_pooled_readers_rotate_read_and_close() {
    let index = TestIndex::new("pool", &[t_node("A", NodeKind::Function)], &[], &[]);
    let path = index.folder().join(::store::location::DATABASE_FILENAME);
    let open = || Store::open_reader(&path).unwrap();
    let graph = StoreGraph::from_stores(open(), vec![open()]);
    for slot in [0, 1, 0, 1] {
        assert!(std::ptr::eq(graph.store(), &graph.readers[slot]), "slot {slot}");
    }
    for id in ["A", "A"] {
        assert_eq!(graph.node_by_id(id).unwrap().id, id);
    }
    graph.close().unwrap();
    assert!(StoreGraph::open(&path).is_ok());
}
