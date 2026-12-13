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
        s.edges.push(IncomingEdge {
            kind: kind.into(),
            ..edge(kind, "inner", false)
        });
    }
    s.nodes.push(node("another", "lib/c.rs", "function", "L1-L2"));
    s.edges
        .extend([edge("another", "inner", false), edge("missing", "inner", false)]);
    let changed = with_hunk(range(4, 4, false), vec![], None, 0);
    let r = blast_radius(&s, vec![changed], "HEAD", Some(1), false).unwrap();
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
