// codechi:test zit
//! `GraphTraverser::new` reads through the reader it is given.

use crate::graph::test_support::graph_fixture;
use crate::graph::traversal::GraphTraverser;

#[test]
fn a_traverser_reads_its_reader() {
    let g = graph_fixture();
    assert_eq!(GraphTraverser::new(&g).get_children("file:main").len(), 3);
}
