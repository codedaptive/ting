// codechi:test zit
//! `get_node_metrics`: graph.test.ts `getNodeMetrics()`.

use crate::graph::queries::GraphQueryManager;
use crate::graph::queries::NodeMetrics;
use crate::graph::test_support::graph_fixture;

#[test]
fn returns_the_metrics_of_a_node() {
    let g = graph_fixture();
    let m = GraphQueryManager::new(&g).get_node_metrics("fn:main");
    assert_eq!(
        m,
        NodeMetrics {
            incoming_edge_count: 1,
            outgoing_edge_count: 5,
            call_count: 4,
            caller_count: 0,
            child_count: 0,
            depth: 1
        }
    );
    let class = GraphQueryManager::new(&g).get_node_metrics("class:DerivedClass");
    assert_eq!((class.child_count, class.depth), (4, 1));
}
