//! Recorded supertype edges read back through the trait.

use resolve_context_memory::MemoryContext;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::test_support::node;
use ::shared_model::Language;
use ::shared_model::NodeKind;

fn class(id: &str) -> ::shared_model::Node {
    node(id, NodeKind::Class, id, id, "a.swift", Language::Swift, 1)
}

#[test]
fn zut_record_supertype_changes_generation_on_each_call() {
    let ctx = MemoryContext::default();
    let before = ctx.supertype_generation();
    ctx.record_supertype("A", "B");
    let after = ctx.supertype_generation();
    assert_ne!(after, before);
    assert_eq!(ctx.supertype_generation(), after);
    ctx.record_supertype("A", "B");
    assert_ne!(ctx.supertype_generation(), after);
}

#[test]
fn supertype_nodes_come_back_in_edge_order_and_unknown_ids_are_dropped() {
    let mut ctx = MemoryContext::default();
    for id in ["A", "B", "C"] {
        ctx.add_node(class(id));
    }
    ctx.record_supertype("A", "C");
    ctx.record_supertype("A", "B");
    ctx.record_supertype("A", "gone");
    let ids: Vec<String> = ctx
        .get_supertype_nodes("A")
        .into_iter()
        .map(|n| n.id)
        .collect();
    assert_eq!(ids, ["C", "B"]);
    assert!(ctx.get_supertype_nodes("B").is_empty());
}
