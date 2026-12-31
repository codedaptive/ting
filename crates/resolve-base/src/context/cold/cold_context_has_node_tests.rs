use super::ColdContext;
use crate::test_support::node;
use ::shared::{Language, NodeKind};
use std::path::Path;
#[test]
fn has_node_uses_only_indexed_ids() {
    let nodes = [node(
        "id",
        NodeKind::Function,
        "name",
        "q",
        "f",
        Language::Rust,
        1,
    )];
    let ctx = ColdContext::new(Path::new("."), &nodes, &[], &[], &[]);
    for (id, expected) in [("id", true), ("name", false)] {
        assert_eq!(ctx.has_node(id), expected, "{id}");
    }
}
