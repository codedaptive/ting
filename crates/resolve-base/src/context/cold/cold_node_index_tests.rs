use super::ColdContext;
use crate::context::ResolutionContext;
use crate::test_support::node;
use ::shared::{Language, Node, NodeKind};
use std::path::Path;
#[test]
fn buckets_preserve_path_line_id_order() {
    let mut nodes = vec![node(
        "module",
        NodeKind::Module,
        "Mod",
        "Mod",
        "m",
        Language::Cobol,
        1,
    )];
    for (id, file, line, name) in [
        ("b", "z", 1, "Run"),
        ("a", "f", 2, "Run"),
        ("z", "f", 1, "Run"),
        ("x", "f", 1, "Run"),
        ("l", "g", 1, "run"),
    ] {
        nodes.push(node(
            id,
            NodeKind::Function,
            name,
            name,
            file,
            Language::Rust,
            line,
        ));
    }
    let ctx = ColdContext::new(Path::new("."), &nodes, &[], &[], &[]);
    let ids = |nodes: &[Node]| nodes.iter().map(|n| n.id.clone()).collect::<Vec<_>>();
    for (case, actual, expected) in [
        (
            "file",
            ids(&ctx.get_nodes_in_file("f")),
            vec!["x", "z", "a"],
        ),
        (
            "shared file",
            ids(&ctx.shared_nodes_in_file("f")),
            vec!["x", "z", "a"],
        ),
        (
            "name",
            ids(&ctx.get_nodes_by_name("Run")),
            vec!["x", "z", "a", "b"],
        ),
        (
            "shared name",
            ids(&ctx.shared_nodes_by_name("Run")),
            vec!["x", "z", "a", "b"],
        ),
        (
            "lower",
            ids(&ctx.shared_nodes_by_lower_name("RUN")),
            vec!["x", "z", "a", "l", "b"],
        ),
        (
            "qualified",
            ids(&ctx.get_nodes_by_qualified_name("Run")),
            vec!["x", "z", "a", "b"],
        ),
        (
            "language kind",
            ids(&ctx.get_nodes_by_language_and_kind(Language::Rust, NodeKind::Function)),
            vec!["x", "z", "a", "l", "b"],
        ),
    ] {
        assert_eq!(actual, expected, "{case}");
    }
    assert!(ctx.has_cobol_module());
}
