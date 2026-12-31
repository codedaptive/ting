// codechi:test rit
use ::shared::NodeKind;
use crate::graph::test_support::t_node;

use super::test_index::TestIndex;

#[test]
fn is_the_reader_the_graph_reads_through() {
    let index = TestIndex::new("store", &[t_node("A", NodeKind::Function)], &[], &[]);
    let store = index.graph.store();
    assert_eq!(store.counts().unwrap().nodes, 1);
    assert_eq!(store.path(), index.folder().join(::store::location::DATABASE_FILENAME));
}
