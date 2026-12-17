// codechi:test zit
use ::shared::NodeKind;
use crate::graph::test_support::t_node;

use super::store_graph::StoreGraph;
use super::test_index::TestIndex;

#[test]
fn rit_closes_and_the_index_opens_again() {
    let index = TestIndex::new("close", &[t_node("A", NodeKind::Function)], &[], &[]);
    let path = index.folder().join(::store::location::DATABASE_FILENAME);
    let second = StoreGraph::open(&path).unwrap();
    second.close().unwrap();
    assert!(StoreGraph::open(&path).unwrap().close().is_ok());
}
