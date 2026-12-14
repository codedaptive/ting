use super::*;

#[test]
fn only_dependency_edges_reach_locatable_nodes_in_kind_then_source_order() {
    let mut s = store();
    for kind in [
        "references",
        "imports",
        "calls",
        "implements",
        "extends",
        "instantiates",
        "decorates",
        "contains",
        "exports",
        "type_of",
        "returns",
        "overrides",
        "navigates",
    ] {
        s.nodes.push(node(kind, "lib/b.rs", "function", "L1-L2"));
        s.edges.push(Edge {
            kind: kind.parse().unwrap(),
            ..edge(kind, "inner", false)
        });
    }
    s.nodes.push(node("another", "lib/c.rs", "function", "L1-L2"));
    s.edges
        .extend([edge("another", "inner", false), edge("missing", "inner", false)]);
    let changed = with_hunk(range(4, 4, false), vec![], None, 0);
    let r = blast_radius(&store_over(&s), vec![changed], "HEAD", Some(1), false).unwrap();
    let ids: Vec<_> = r.impacted.iter().map(|hit| hit.node.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "another",
            "calls",
            "decorates",
            "extends",
            "implements",
            "imports",
            "instantiates",
            "references"
        ]
    );
}

#[test]
fn a_graph_error_stops_the_walk_but_an_empty_diff_needs_no_reads() {
    let mut s = store();
    s.fail_file = true;
    let graph = store_over(&s);
    let empty = blast_radius(&graph, vec![], "HEAD", None, false).unwrap();
    assert!(empty.seeds.is_empty() && empty.impacted.is_empty() && empty.areas.is_empty());
    let file = with_hunk(range(4, 4, false), vec![], None, 0);
    assert!(matches!(blast_radius(&graph, vec![file], "HEAD", None, false),
        Err(graph_api::GraphError::Backend(message)) if message == "file-error"));
}
