use super::cold_context_tests::{edge, reference};
use super::ColdContext;
use crate::context::ResolutionContext;
use crate::test_support::node;
use ::shared::{EdgeKind, Language, NodeKind};
use std::path::Path;
#[test]
fn initial_edges_resolve_in_edge_order() {
    let nodes = ["a", "z"].map(|id| node(id, NodeKind::Module, id, id, "a.rs", Language::Rust, 1));
    let edges = [
        edge(EdgeKind::Implements, "a"),
        edge(EdgeKind::Extends, "z"),
        edge(EdgeKind::Extends, "z"),
        edge(EdgeKind::Calls, "a"),
    ];
    let ctx = ColdContext::new(Path::new("."), &nodes, &[], &edges, &[]);
    assert_eq!(
        ctx.get_supertype_nodes("child")
            .iter()
            .map(|n| n.id.as_str())
            .collect::<Vec<_>>(),
        ["z", "a"]
    );
}
#[test]
fn initial_names_are_sorted_and_distinct() {
    let mut refs = [
        reference(1, "Z"),
        reference(2, "A"),
        reference(3, "A"),
        reference(4, "Other"),
    ];
    refs[3].row_id = None;
    let ctx = ColdContext::new(Path::new("."), &[], &[], &[], &refs);
    assert_eq!(ctx.get_unresolved_supertype_names("child"), ["A", "Z"]);
}
