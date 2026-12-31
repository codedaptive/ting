// codechi:test rit
use super::expand_context_tests::n;
use super::*;
use ::shared::NodeKind;
use ::graph::graph::traversal::Subgraph;
#[test]
fn cap_prioritizes_entry_points_in_collection_order() {
    let mut sub = Subgraph::default();
    for id in ["a", "b", "c"] {
        sub.insert(n(id, NodeKind::Function));
    }
    sub.roots = vec!["c".into()];
    let cut = cap_context_subgraph(
        sub,
        &FindRelevantContextOptions {
            max_nodes: 1,
            ..Default::default()
        },
    );
    assert_eq!(cut.nodes()[0].id, "c");
}
