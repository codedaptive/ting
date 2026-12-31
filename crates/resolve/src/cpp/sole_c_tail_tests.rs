// codechi:test rit
//! `sole_c_tail`: the only visible C type of a name by its qualified tail, the holder's own file first.

use super::sole_c_tail::sole_c_tail;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn holder() -> Node {
    node("holder", NodeKind::Struct, "T", "Owner::T", "a.c", Language::C, 1)
}

fn tail(ctx: &MemoryContext) -> Option<String> {
    sole_c_tail(&["T".to_owned()], &holder(), ctx, |n: &Node| n.file_path != "hidden.h").map(|n| n.id)
}

#[test]
fn zut_the_one_c_type_by_its_tail() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(holder());
    ctx.add_node(node("c_type", NodeKind::Struct, "T", "unrelated::T", "b.h", Language::C, 1));
    ctx.add_node(node("hidden", NodeKind::Struct, "T", "T", "hidden.h", Language::C, 1));
    ctx.add_node(node("cpp_type", NodeKind::Struct, "T", "x::T", "b.hpp", Language::Cpp, 1));
    ctx.add_node(node("longer", NodeKind::Struct, "T", "x::MyT", "b.h", Language::C, 1));
    assert_eq!(tail(&ctx).as_deref(), Some("c_type"));
}

#[test]
fn zut_own_file_wins_over_others() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("own", NodeKind::Struct, "T", "T", "a.c", Language::C, 5));
    ctx.add_node(node("header", NodeKind::Struct, "T", "T", "b.h", Language::C, 1));
    assert_eq!(tail(&ctx).as_deref(), Some("own"));
}

#[test]
fn zut_several_or_only_the_holder_is_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(holder());
    assert_eq!(tail(&ctx), None);
    ctx.add_node(node("b", NodeKind::Struct, "T", "T", "b.h", Language::C, 1));
    ctx.add_node(node("c", NodeKind::Struct, "T", "T", "c.h", Language::C, 1));
    assert_eq!(tail(&ctx), None);
}
