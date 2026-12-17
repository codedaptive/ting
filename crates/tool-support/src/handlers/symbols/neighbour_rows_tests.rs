// codechi:test zit
use super::{neighbour_nodes, NeighbourRows, NeighbourSide};
use ::shared::EdgeKind;
use ::shared::NodeKind;
use crate::handlers::test_graph::edge;
use crate::handlers::test_graph::graph_project;
use crate::handlers::test_graph::symbol;

#[test]
fn empty_rows_have_no_annotations() {
    let rows = NeighbourRows::default();
    assert!(rows.nodes.is_empty());
    assert!(rows.labels.is_empty());
    assert!(rows.locations.is_empty());
    assert!(rows.recursive.is_empty());
}

#[test]
fn rit_overloads_merge_caller_sites_but_keep_first_row_labels_and_recursion() {
    let nodes = [
        symbol("a", NodeKind::Function, "target", "src/a.rs", 1),
        symbol("b", NodeKind::Function, "target", "src/a.rs", 4),
        symbol("c", NodeKind::Function, "caller", "src/c.rs", 2),
    ];
    let edges = [("c", "a", EdgeKind::Imports, 9), ("c", "b", EdgeKind::Calls, 10),
        ("c", "b", EdgeKind::Calls, 9), ("a", "a", EdgeKind::Calls, 3),
        ("a", "b", EdgeKind::References, 6)].map(|(source, target, kind, line)| {
            let mut e = edge(source, target, kind);
            e.line = Some(line);
            e
        });
    let project = graph_project("neighbour-overload-sites", &nodes, &edges);
    let opened = project.open();
    let rows = neighbour_nodes(&opened, &nodes[..2], NeighbourSide::Callers);
    // Reader order: incoming edges sort by kind text, so a's own `calls` edge comes before c's `imports` edge.
    assert_eq!(rows.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["a", "c"]);
    assert_eq!(rows.locations["c"], ":9, 10");
    assert_eq!(rows.labels["c"], "import");
    assert_eq!(rows.locations["a"], ":3, 6");
    assert!(rows.recursive.contains("a"));
    assert!(!rows.labels.contains_key("a"));

    let rows = neighbour_nodes(&opened, &[nodes[1].clone(), nodes[0].clone()], NeighbourSide::Callers);
    assert_eq!(rows.locations["a"], ":3, 6");
    assert_eq!(rows.labels["a"], "reference");
    assert!(!rows.recursive.contains("a"));
}

#[test]
fn rit_callees_keep_first_row_annotations_and_declaration_locations() {
    let nodes = [
        symbol("a", NodeKind::Function, "target", "src/a.rs", 1),
        symbol("b", NodeKind::Function, "target", "src/a.rs", 4),
    ];
    let project = graph_project("neighbour-overload-callees", &nodes, &[
        edge("a", "b", EdgeKind::Imports), edge("b", "b", EdgeKind::Calls),
    ]);
    let rows = neighbour_nodes(&project.open(), &nodes, NeighbourSide::Callees);
    assert_eq!(rows.nodes.len(), 1);
    assert_eq!(rows.nodes[0].id, "b");
    assert_eq!(rows.labels["b"], "import");
    assert!(rows.locations.is_empty());
    assert!(rows.recursive.is_empty());
}
