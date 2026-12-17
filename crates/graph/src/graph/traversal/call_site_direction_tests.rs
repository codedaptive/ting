// codechi:test zit
use ::shared::EdgeKind as E;
use ::shared::NodeKind as K;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::edge;
use crate::graph::test_support::t_node;
use crate::graph::traversal::CallSiteDirection as D;
use crate::graph::traversal::GraphTraverser;

#[test]
fn call_site_directions_are_distinct_copy_and_eq() {
    fn copy_and_compare<T: Copy + Eq + std::fmt::Debug>(value: T) {
        let copied = value;
        assert_eq!(copied, value);
    }

    copy_and_compare(D::Callers);
    copy_and_compare(D::Callees);
    assert_ne!(D::Callers, D::Callees);
}

#[test]
fn call_site_directions_select_the_matching_edge_endpoint() {
    let g = InMemoryGraph::new(
        vec![t_node("source", K::Function), t_node("target", K::Function)],
        vec![edge("source", "target", E::Calls, Some(7))],
        vec![],
    );
    let traverser = GraphTraverser::new(&g);
    for (id, direction, neighbour) in [
        ("target", D::Callers, "source"),
        ("source", D::Callees, "target"),
    ] {
        let rows = traverser.get_call_sites(id, direction);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].node, t_node(neighbour, K::Function));
        assert_eq!(rows[0].edges, vec![edge("source", "target", E::Calls, Some(7))]);
        assert!(!rows[0].recursive);
    }
}
