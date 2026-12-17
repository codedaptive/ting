// codechi:test zit
//! `get_filtered_subgraph`: kept nodes in kind order, edges among them.

use crate::graph::queries::GraphQueryManager;
use crate::graph::test_support::graph_fixture;

#[test]
fn keeps_the_filtered_nodes_and_the_edges_between_them() {
    let g = graph_fixture();
    let q = GraphQueryManager::new(&g);
    let sub = q.get_filtered_subgraph(&|n| n.file_path == "src/utils.ts", true);
    let ids: Vec<&str> = sub.nodes().iter().map(|n| n.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "file:utils",
            "fn:formatValue",
            "fn:processValue",
            "fn:doubleValue",
            "fn:unusedHelper"
        ]
    );
    assert_eq!(sub.edges.len(), 5);
    assert!(sub.roots.is_empty());
    assert!(q
        .get_filtered_subgraph(&|n| n.file_path == "src/utils.ts", false)
        .edges
        .is_empty());
}
