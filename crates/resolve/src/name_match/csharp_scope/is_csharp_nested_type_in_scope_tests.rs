// codechi:test rit
//! Fork `isCsharpNestedTypeInScope` (`name-matcher.ts:8262-8276`).

use super::is_csharp_nested_type_in_scope::is_csharp_nested_type_in_scope;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn class(id: &str, qualified_name: &str, file: &str, start: u32, end: u32) -> Node {
    let name = qualified_name.rsplit("::").next().unwrap();
    let mut n = node(id, NodeKind::Class, name, qualified_name, file, Language::Csharp, start);
    n.end_line = end;
    n
}

/// `Outer` (1-6) holds `Source` (2) and `Inner` (3-5); `Derived : Outer` (1-3) and `Plain` (5-7) are in `use.cs`.
fn project() -> MemoryContext {
    let mut ctx = context_of(vec![
        class("outer", "Outer", "outer.cs", 1, 6),
        class("source", "Outer::Source", "outer.cs", 2, 2),
        class("inner", "Outer::Inner", "outer.cs", 3, 5),
        class("derived", "Derived", "use.cs", 1, 3),
        class("plain", "Plain", "use.cs", 5, 7),
    ]);
    ctx.add_file("outer.cs", "class Outer {\n class Source {}\n class Inner {\n  void M() {}\n }\n}\n");
    ctx.add_file("use.cs", "class Derived : Outer {\n void M() {}\n}\n\nclass Plain {\n void M() {}\n}\n");
    ctx
}

fn in_scope(ctx: &MemoryContext, candidate: &str, file: &str, line: u32) -> bool {
    let n = ctx.get_node_by_id(candidate).unwrap();
    let r = uref("caller", &n.name, EdgeKind::References.into(), file, Language::Csharp, line);
    is_csharp_nested_type_in_scope(&n, &r, ctx, &ExactNameMemo::default())
}

#[test]
fn csharp_nested_type_is_reached_from_inside_its_owner_at_any_depth() {
    let ctx = project();
    assert!(in_scope(&ctx, "source", "outer.cs", 1));
    assert!(in_scope(&ctx, "source", "outer.cs", 4));
}

#[test]
fn csharp_nested_type_is_reached_from_a_type_deriving_from_its_owner() {
    assert!(in_scope(&project(), "source", "use.cs", 2));
}

#[test]
fn csharp_nested_type_is_not_reached_from_an_unrelated_type_or_outside_any() {
    let ctx = project();
    assert!(!in_scope(&ctx, "source", "use.cs", 6));
    assert!(!in_scope(&ctx, "source", "use.cs", 4));
}

#[test]
fn csharp_type_owned_by_a_namespace_or_by_nothing_is_not_judged() {
    let mut ctx = project();
    ctx.add_node(class("ns", "App.Models::Order", "order.cs", 1, 1));
    assert!(in_scope(&ctx, "ns", "use.cs", 6));
    assert!(in_scope(&ctx, "outer", "use.cs", 6));
}
