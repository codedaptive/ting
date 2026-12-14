use resolve_context_memory::MemoryContext;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::test_support::node;
use ::shared_model::Language;
use ::shared_model::NodeKind;

#[test]
fn shared_node_reads_default_to_the_owned_nodes_in_order() {
    let mut ctx = MemoryContext::default();
    for (id, name, file) in [("1", "run", "a.ts"), ("2", "run", "b.ts"), ("3", "Box", "a.ts")] {
        let qualified = format!("{file}::{name}");
        ctx.add_node(node(id, NodeKind::Function, name, &qualified, file, Language::Typescript, 1));
    }
    let context: &dyn ResolutionContext = &ctx;
    let ids = |nodes: &[::shared_model::Node]| nodes.iter().map(|n| n.id.clone()).collect::<Vec<_>>();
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
