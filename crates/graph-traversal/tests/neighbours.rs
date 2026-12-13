#[path = "../../graph/tests/support/rows.rs"]
mod support;

use ::shared::EdgeKind as E;
use ::shared::NodeKind as K;
use graph_reader::InMemoryGraph;
use graph_traversal::CallSiteDirection as D;
use graph_traversal::GraphTraverser;
use support::edge;
use support::t_node;

#[test]
fn call_site_rows_group_all_sites_by_caller() {
    let g = InMemoryGraph::new(
        ["log", "build", "once"].iter().map(|id| t_node(id, K::Function)).collect(),
        vec![
            edge("build", "log", E::Calls, Some(10)),
            edge("once", "log", E::Calls, Some(4)),
            edge("build", "log", E::Calls, Some(9)),
        ],
        vec![],
    );
    let rows = GraphTraverser::new(&g).get_call_sites("log", D::Callers);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].node.id, "build");
    assert!(!rows[0].recursive);
    assert_eq!(rows[0].edges.iter().map(|e| e.line).collect::<Vec<_>>(), [Some(9), Some(10)]);
    assert_eq!(rows[1].node.id, "once");
    assert!(!rows[1].recursive);
    assert_eq!(rows[1].edges.iter().map(|e| e.line).collect::<Vec<_>>(), [Some(4)]);
}

#[test]
fn call_site_self_call_is_recursive_in_both_directions() {
    let g = InMemoryGraph::new(vec![t_node("f", K::Function)], vec![edge("f", "f", E::Calls, Some(2))], vec![]);
    for direction in [D::Callers, D::Callees] {
        let rows = GraphTraverser::new(&g).get_call_sites("f", direction);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].node.id, "f");
        assert!(rows[0].recursive);
        assert_eq!(rows[0].edges.iter().map(|e| e.line).collect::<Vec<_>>(), [Some(2)]);
    }
}

#[test]
fn call_site_non_recursive_rows_match_depth_one_walks_in_order() {
    let ids = ["a", "b", "c", "d"];
    let g = InMemoryGraph::new(
        ids.iter().map(|id| t_node(id, K::Function)).collect(),
        vec![
            edge("a", "b", E::Calls, Some(10)),
            edge("a", "b", E::Calls, Some(9)),
            edge("c", "b", E::References, Some(3)),
            edge("c", "b", E::References, Some(4)),
            edge("d", "b", E::Instantiates, Some(5)),
            edge("b", "b", E::Calls, Some(2)),
            edge("b", "d", E::References, Some(7)),
            edge("a", "c", E::Contains, Some(1)),
        ],
        vec![],
    );
    let traverser = GraphTraverser::new(&g);
    for id in ids {
        for direction in [D::Callers, D::Callees] {
            let expected = match direction {
                D::Callers => traverser.get_callers(id, 1),
                D::Callees => traverser.get_callees(id, 1),
            }
            .into_iter()
            .map(|row| (row.node.id, row.edge.line, row.edge.kind))
            .collect::<Vec<_>>();
            let actual = traverser
                .get_call_sites(id, direction)
                .into_iter()
                .filter(|row| !row.recursive)
                .map(|row| (row.node.id, row.edges[0].line, row.edges[0].kind))
                .collect::<Vec<_>>();
            assert_eq!(actual, expected, "{id} {direction:?}");
        }
    }
}

#[test]
fn call_site_missing_neighbours_are_skipped_in_both_directions() {
    let g = InMemoryGraph::new(
        vec![t_node("f", K::Function), t_node("present", K::Function)],
        vec![
            edge("missing_in", "f", E::Calls, Some(1)),
            edge("present", "f", E::Calls, Some(2)),
            edge("f", "missing_out", E::Calls, Some(3)),
            edge("f", "present", E::Calls, Some(4)),
        ],
        vec![],
    );
    let traverser = GraphTraverser::new(&g);
    for (direction, line) in [(D::Callers, 2), (D::Callees, 4)] {
        let rows = traverser.get_call_sites("f", direction);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].node.id, "present");
        assert_eq!(rows[0].edges.iter().map(|e| e.line).collect::<Vec<_>>(), [Some(line)]);
    }
    assert!(traverser.get_call_sites("isolated", D::Callers).is_empty());
    assert!(traverser.get_call_sites("isolated", D::Callees).is_empty());
}

#[test]
fn every_caller_within_n_hops_each_once_1974() {
    let g = InMemoryGraph::new(
        ["t", "a", "b", "c"].iter().map(|n| t_node(n, K::Function)).collect(),
        vec![
            edge("a", "t", E::Calls, Some(1)),
            edge("b", "a", E::Calls, Some(2)),
            edge("b", "t", E::Calls, Some(3)),
            edge("c", "b", E::Calls, Some(4)),
        ],
        vec![],
    );
    let ids: Vec<String> = GraphTraverser::new(&g).get_callers("t", 2).into_iter().map(|c| c.node.id).collect();
    // Order is the walk's: a (depth 1), b through a at depth 2, then b again directly, which reaches c.
    assert_eq!(ids, ["a", "b", "c"]);
}

#[test]
fn every_callee_within_n_hops_each_once_1974() {
    let g = InMemoryGraph::new(
        ["t", "a", "b", "c"].iter().map(|n| t_node(n, K::Function)).collect(),
        vec![
            edge("t", "a", E::Calls, Some(1)),
            edge("a", "b", E::Calls, Some(2)),
            edge("t", "b", E::Calls, Some(3)),
            edge("b", "c", E::Calls, Some(4)),
        ],
        vec![],
    );
    let mut ids: Vec<String> = GraphTraverser::new(&g).get_callees("t", 2).into_iter().map(|c| c.node.id).collect();
    ids.sort();
    assert_eq!(ids, ["a", "b", "c"]);
}
