use crate::SynthesisGraph;
use shared_model::{EdgeKind, Language, NodeKind};

/// Check a graph with a Rust function, its outgoing call and one parked supertype.
pub fn synthesis_graph(graph: &dyn SynthesisGraph) {
    let a = graph.node_by_id("a").unwrap();
    assert_eq!(a.name, "run");
    assert_eq!(graph.nodes_of_kind(NodeKind::Function), [a.clone()]);
    assert_eq!(graph.nodes_by_name("run"), [a]);
    assert!(graph.nodes_by_name("Run").is_empty());
    assert!(graph.node_by_id("missing").is_none());
    assert_eq!(graph.file_languages(), [Language::Rust].into_iter().collect());
    let edges = graph.edges_out("a", &[]);
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].target, "b");
    assert_eq!(graph.edges_in("b", &[EdgeKind::Calls]), edges);
    assert!(graph.edges_out("a", &[EdgeKind::Imports]).is_empty());
    assert!(graph.edges_in("a", &[]).is_empty());
    let failed = graph.failed_references_from_nodes(&["a"], &[EdgeKind::Extends.into()]);
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0].reference_name, "Base");
    assert!(graph.failed_references_from_nodes(&[], &[EdgeKind::Extends.into()]).is_empty());
}
