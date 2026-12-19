use super::cold_context_tests::{edge, reference};
use super::ColdContext;
use crate::context::ResolutionContext;
use crate::test_support::node;
use ::shared::EdgeKind;
use ::shared::{Language, NodeKind};
use std::path::Path;
#[test]
fn changes_generation_once_per_effective_batch() {
    let refs = [reference(1, "Z"), reference(2, "A")];
    let nodes = ["a", "z"].map(|id| node(id, NodeKind::Module, id, id, "a.rs", Language::Rust, 1));
    let ctx = ColdContext::new(Path::new("."), &nodes, &[], &[], &refs);
    assert_eq!(ctx.supertype_generation(), 0);
    let edges = [
        edge(EdgeKind::Implements, "a"),
        edge(EdgeKind::Extends, "z"),
        edge(EdgeKind::Extends, "z"),
    ];
    ctx.record_supertype_batch(&edges, &[]);
    assert_eq!(ctx.supertype_generation(), 1);
    assert_eq!(
        ctx.get_supertype_nodes("child")
            .iter()
            .map(|n| n.id.as_str())
            .collect::<Vec<_>>(),
        ["z", "a"]
    );
    for (source, id, generation, expected) in [
        ("other", 1, 1, vec!["A", "Z"]),
        ("child", 1, 2, vec!["A"]),
        ("child", 1, 2, vec!["A"]),
        ("child", 2, 3, vec![]),
    ] {
        ctx.record_supertype_batch(&edges, &[(source, id)]);
        assert_eq!(ctx.supertype_generation(), generation);
        assert_eq!(ctx.get_unresolved_supertype_names("child"), expected);
    }
}
