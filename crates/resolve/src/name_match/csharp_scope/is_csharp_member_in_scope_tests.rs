// codechi:test rit
//! Fork `isCsharpMemberInScope` (`name-matcher.ts:7940-7961`).

use super::is_csharp_member_in_scope::is_csharp_member_in_scope;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn class(name: &str, file: &str, start: u32, end: u32) -> Node {
    let mut n = node(name, NodeKind::Class, name, &format!("App::{name}"), file, Language::Csharp, start);
    n.end_line = end;
    n
}

fn member(kind: NodeKind, qualified_name: &str) -> Node {
    node("m", kind, "Helper", qualified_name, "other.cs", Language::Csharp, 1)
}

/// `Current : Mid` (2-4) calls `Helper` on line 3; `Mid : Base` and `Base` are elsewhere.
fn project(call: &str) -> MemoryContext {
    let types = vec![class("Current", "main.cs", 2, 4), class("Mid", "mid.cs", 1, 1), class("Base", "base.cs", 1, 1)];
    let mut ctx = context_of(types);
    let source = format!("using static App.Tools;\nclass Current : Mid {{\n  void Run() {{ {call}; }}\n}}\n");
    ctx.add_file("main.cs", &source);
    ctx.add_file("mid.cs", "class Mid : Base {}\n");
    ctx.add_file("base.cs", "class Base {}\n");
    ctx
}

fn in_scope(ctx: &MemoryContext, n: &Node, line: u32) -> bool {
    let mut r = uref("caller", "Helper", EdgeKind::Calls.into(), "main.cs", Language::Csharp, line);
    r.column = 15;
    is_csharp_member_in_scope(n, &r, ctx, &ExactNameMemo::default())
}

#[test]
fn csharp_member_of_an_enclosing_type_or_its_supertypes_is_in_scope() {
    let ctx = project("Helper()");
    for owner in ["App::Current", "App::Mid", "Lib.App::Base"] {
        assert!(in_scope(&ctx, &member(NodeKind::Method, &format!("{owner}::Helper")), 3), "{owner}");
    }
    assert!(!in_scope(&ctx, &member(NodeKind::Method, "App::Other::Helper"), 3));
}

#[test]
fn csharp_member_of_a_static_using_type_is_in_scope() {
    let ctx = project("Helper()");
    assert!(in_scope(&ctx, &member(NodeKind::Property, "App.Tools::Helper"), 3));
    assert!(in_scope(&ctx, &member(NodeKind::Field, "Lib.Tools::Helper"), 3));
}

#[test]
fn csharp_member_rule_judges_only_owned_members_without_a_receiver_inside_a_type() {
    let ctx = project("Helper()");
    assert!(in_scope(&ctx, &member(NodeKind::Class, "App::Other::Helper"), 3));
    assert!(in_scope(&ctx, &member(NodeKind::Method, "Helper"), 3));
    assert!(in_scope(&ctx, &member(NodeKind::Method, "App::Other::Helper"), 1));
    let chained = project("a.Helper()");
    let mut r = uref("caller", "Helper", EdgeKind::Calls.into(), "main.cs", Language::Csharp, 3);
    r.column = 17;
    let n = member(NodeKind::Method, "App::Other::Helper");
    assert!(is_csharp_member_in_scope(&n, &r, &chained, &ExactNameMemo::default()));
}
