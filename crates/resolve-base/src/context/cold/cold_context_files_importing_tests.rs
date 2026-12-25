// codechi:test zut
use super::{cold_context_tests::edge, ColdContext};
use crate::context::ResolutionContext;
use crate::test_support::node;
use ::shared::{Edge, EdgeKind, Language, NodeKind};
use std::path::Path;

#[test]
fn zut_files_importing() {
    let mut nodes = ["a", "b", "c", "d"].map(|id| {
        node(id, NodeKind::File, id, id, id, Language::Typescript, 1)
    }).to_vec();
    nodes.push(node("x", NodeKind::Function, "x", "c.x", "c", Language::Typescript, 1));
    let edges = [("b", "a"), ("b", "c"), ("a", "x"), ("b", "c"), ("d", "d")]
        .map(|(source, target)| Edge { source: source.into(), ..edge(EdgeKind::Imports, target) });
    let ctx = ColdContext::new(Path::new("."), &nodes, &[], &edges, &[]);
    for (file, expected) in [("b", vec![]), ("a", vec!["b"]), ("c", vec!["a", "b"]), ("d", vec![])] {
        assert_eq!(ctx.files_importing(file), expected, "{file}");
    }
}
