// codechi:test rit
use super::super::rendering::explore_render_fixture_tests::gather;
use super::focus_explore_gather::focus_explore_gather;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tool_support::project::test_project::node;

fn calls(source: &str, target: &str) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata: None,
        line: None,
        column: None,
        provenance: None,
    }
}

/// Subgraph `a` and `c` in `src/a.ts`, `b` in `src/other`; roots `a` and `b`; edges `a` to `b` and `a` to `c`.
fn mixed_gather() -> super::ExploreGather {
    let mut g = gather();
    for (id, path) in [
        ("a", "src/a.ts"),
        ("b", "src/other/b.ts"),
        ("c", "src/a.ts"),
    ] {
        g.subgraph
            .insert(node(id, NodeKind::Function, path, Language::Typescript));
    }
    g.subgraph.roots = vec!["a".into(), "b".into()];
    g.subgraph.edges = vec![calls("a", "b"), calls("a", "c")];
    g
}

#[test]
fn a_focus_keeps_in_focus_nodes_roots_and_edges_and_flags_the_drop() {
    let mut g = mixed_gather();
    let focus = vec!["src/a.ts".to_string()];
    focus_explore_gather(&mut g, Some(focus.as_slice()));
    let ids: Vec<&str> = g.subgraph.nodes().iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["a", "c"]);
    assert_eq!(g.subgraph.roots, ["a"]);
    let targets: Vec<&str> = g.subgraph.edges.iter().map(|e| e.target.as_str()).collect();
    assert_eq!(targets, ["c"]);
    assert!(g.focus_dropped);
}

#[test]
fn without_a_focus_the_subgraph_is_untouched_and_nothing_is_dropped() {
    let mut g = mixed_gather();
    focus_explore_gather(&mut g, None);
    assert_eq!(g.subgraph.nodes().len(), 3);
    assert_eq!(g.subgraph.roots, ["a", "b"]);
    assert_eq!(g.subgraph.edges.len(), 2);
    assert!(!g.focus_dropped);
}
