// codechi:test rit
use super::own_method::own_method;
use ::resolve_base::{context::MemoryContext, test_support::node};
use ::shared::{Language, Node, NodeKind};

fn add(ctx: &mut MemoryContext, id: &str, kind: NodeKind, qualified: &str, file: &str, at: (u32, u32), is_static: Option<bool>) -> Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    let mut n = node(id, kind, name, qualified, file, Language::Typescript, at.0);
    n.end_line = at.0;
    n.start_column = at.1;
    n.is_static = is_static;
    ctx.add_node(n.clone());
    n
}

fn store(ctx: &mut MemoryContext) -> Node {
    let mut cls = node("Store", NodeKind::Class, "Store", "Store", "s.ts", Language::Typescript, 1);
    cls.end_line = 10;
    ctx.add_node(cls.clone());
    cls
}

// Fork js-super-calls.ts:128-139: of the overload signatures and the body, the body, which comes last.
#[test]
fn zut_last_overload_by_line_then_column() {
    let mut ctx = MemoryContext::default();
    let cls = store(&mut ctx);
    add(&mut ctx, "sig1", NodeKind::Method, "Store::get", "s.ts", (2, 2), None);
    add(&mut ctx, "body", NodeKind::Method, "Store::get", "s.ts", (4, 2), None);
    add(&mut ctx, "sig2", NodeKind::Method, "Store::get", "s.ts", (3, 2), None);
    assert_eq!(own_method(&cls, "get", false, &ctx).map(|m| m.id).as_deref(), Some("body"));
}

#[test]
fn zut_same_line_takes_the_later_column() {
    let mut ctx = MemoryContext::default();
    let cls = store(&mut ctx);
    add(&mut ctx, "right", NodeKind::Method, "Store::get", "s.ts", (2, 30), None);
    add(&mut ctx, "left", NodeKind::Method, "Store::get", "s.ts", (2, 2), None);
    assert_eq!(own_method(&cls, "get", false, &ctx).map(|m| m.id).as_deref(), Some("right"));
}

#[test]
fn zut_static_and_instance_do_not_mix() {
    let mut ctx = MemoryContext::default();
    let cls = store(&mut ctx);
    add(&mut ctx, "inst", NodeKind::Method, "Store::make", "s.ts", (2, 2), None);
    add(&mut ctx, "stat", NodeKind::Method, "Store::make", "s.ts", (3, 2), Some(true));
    assert_eq!(own_method(&cls, "make", false, &ctx).map(|m| m.id).as_deref(), Some("inst"));
    assert_eq!(own_method(&cls, "make", true, &ctx).map(|m| m.id).as_deref(), Some("stat"));
}

#[test]
fn zut_outside_the_class_or_not_a_method_is_not_its_own() {
    let mut ctx = MemoryContext::default();
    let cls = store(&mut ctx);
    add(&mut ctx, "later", NodeKind::Method, "Store::get", "s.ts", (12, 2), None);
    add(&mut ctx, "elsewhere", NodeKind::Method, "Store::get", "other.ts", (2, 2), None);
    add(&mut ctx, "field", NodeKind::Property, "Store::get", "s.ts", (2, 2), None);
    assert_eq!(own_method(&cls, "get", false, &ctx), None);
}
