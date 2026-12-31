// codechi:test zut
use super::{MemoryContext, ResolutionContext};
use crate::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn project_root_defaults_to_none_without_a_disk_root() {
    let context: &dyn ResolutionContext = &MemoryContext::default();
    assert_eq!(context.project_root(), None);
}

#[test]
fn shared_node_reads_default_to_the_owned_nodes_in_order() {
    let mut ctx = MemoryContext::default();
    for (id, name, file) in [("1", "run", "a.ts"), ("2", "run", "b.ts"), ("3", "Box", "a.ts")] {
        let qualified = format!("{file}::{name}");
        ctx.add_node(node(id, NodeKind::Function, name, &qualified, file, Language::Typescript, 1));
    }
    let context: &dyn ResolutionContext = &ctx;
    let ids = |nodes: &[::shared::Node]| nodes.iter().map(|n| n.id.clone()).collect::<Vec<_>>();
    let cases: [(&str, Vec<String>, Vec<String>, &[&str]); 4] = [
        ("by name", ids(&context.shared_nodes_by_name("run")), ids(&context.get_nodes_by_name("run")), &["1", "2"]),
        ("in file", ids(&context.shared_nodes_in_file("a.ts")), ids(&context.get_nodes_in_file("a.ts")), &["1", "3"]),
        ("missing name", ids(&context.shared_nodes_by_name("nope")), ids(&context.get_nodes_by_name("nope")), &[]),
        ("missing file", ids(&context.shared_nodes_in_file("c.ts")), ids(&context.get_nodes_in_file("c.ts")), &[]),
    ];
    for (case, shared, owned, expected) in cases {
        assert_eq!(shared, expected, "{case}: shared");
        assert_eq!(owned, expected, "{case}: owned");
    }
}

#[test]
fn language_and_kind_default_preserves_file_then_in_file_order() {
    let mut ctx = MemoryContext::default();
    for (id, file, language, kind) in [
        ("b", "b.rs", Language::Rust, NodeKind::Function),
        ("z", "a.rs", Language::Rust, NodeKind::Function),
        ("module", "a.rs", Language::Rust, NodeKind::Module),
        ("other", "a.rs", Language::Typescript, NodeKind::Function),
        ("a", "a.rs", Language::Rust, NodeKind::Function),
    ] {
        ctx.add_file(file, "");
        ctx.add_node(node(id, kind, id, id, file, language, 1));
    }
    let nodes = ctx.get_nodes_by_language_and_kind(Language::Rust, NodeKind::Function);
    assert_eq!(nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["z", "a", "b"]);
}
