use super::ColdContext;
use crate::context::ResolutionContext;
use crate::test_support::node;
use ::shared::{Language, NodeKind};
use std::path::Path;
#[test]
fn last_node_wins_and_empty_fields_are_skipped() {
    let nodes = [
        ("id", "first", "f"),
        ("", "empty_id", "f"),
        ("no_name", "", "f"),
        ("no_file", "bad", ""),
        ("id", "last", "f"),
    ]
    .map(|(id, name, file)| node(id, NodeKind::Function, name, name, file, Language::Rust, 1));
    let ctx = ColdContext::new(Path::new("."), &nodes, &[], &[], &[]);
    for (id, expected) in [
        ("id", Some("last")),
        ("", None),
        ("no_name", None),
        ("no_file", None),
    ] {
        assert_eq!(
            ctx.get_node_by_id(id).map(|n| n.name).as_deref(),
            expected,
            "{id}"
        );
    }
    assert!(ctx.get_nodes_by_name("first").is_empty());
}
