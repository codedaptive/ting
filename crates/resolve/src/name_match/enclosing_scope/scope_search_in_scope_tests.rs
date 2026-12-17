// codechi:test rit
use std::ops::ControlFlow;

use super::receiver_kind::ReceiverKind;
use super::scope_search::ScopeSearch;
use ::resolve_base::{context::MemoryContext, test_support::{node, uref}};
use ::shared::{EdgeKind, Language, Node, NodeKind};

/// A Java file whose line 1 declares `header` and whose line 2 holds the call.
fn java(header: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.java", &format!("{header} {{\n  void run() {{ save(); }}\n}}\n"));
    let mut owner = node("owner", NodeKind::Class, "Inner", "Inner", "A.java", Language::Java, 1);
    owner.end_line = 3;
    ctx.add_node(owner);
    ctx
}

fn step(ctx: &MemoryContext, candidates: &[Node], receiver: ReceiverKind, scope: &str, simple: &str) -> ControlFlow<Option<String>> {
    let r = uref("caller", "save", EdgeKind::Calls.into(), "A.java", Language::Java, 2);
    let refs: Vec<&Node> = candidates.iter().collect();
    let search = ScopeSearch::new(&r, &refs, ctx, receiver);
    match search.in_scope(scope, simple) {
        ControlFlow::Break(found) => ControlFlow::Break(found.map(|n| n.id.clone())),
        ControlFlow::Continue(()) => ControlFlow::Continue(()),
    }
}

fn local() -> Vec<Node> {
    vec![node("local", NodeKind::Function, "save", "outer::save", "A.java", Language::Java, 2)]
}

// Fork name-matcher.ts:14390-14397: a scope no type declares is a function; only a bare call sees its locals.
#[test]
fn zut_bare_call_sees_enclosing_function_local() {
    assert_eq!(step(&java("class Inner"), &local(), ReceiverKind::Bare, "outer", "outer"), ControlFlow::Break(Some("local".into())));
}

#[test]
fn zut_this_call_skips_function_scope() {
    assert_eq!(step(&java("class Inner"), &local(), ReceiverKind::This, "outer", "outer"), ControlFlow::Continue(()));
}

// Fork name-matcher.ts:14411-14413: `this` is the innermost instance.
#[test]
fn zut_this_call_stops_at_innermost_type() {
    assert_eq!(step(&java("class Inner"), &[], ReceiverKind::This, "Inner", "Inner"), ControlFlow::Break(None));
}

// Fork name-matcher.ts:14414: a bare call goes on to the outer class past a type without supertypes.
#[test]
fn zut_bare_call_continues_past_type_without_supertypes() {
    assert_eq!(step(&java("class Inner"), &[], ReceiverKind::Bare, "Inner", "Inner"), ControlFlow::Continue(()));
}

// Fork name-matcher.ts:14414: a supertype outside the index may declare the name, so the walk stops.
#[test]
fn zut_bare_call_stops_at_unindexed_supertype() {
    assert_eq!(step(&java("class Inner extends View"), &[], ReceiverKind::Bare, "Inner", "Inner"), ControlFlow::Break(None));
}

// Fork name-matcher.ts:14284-14286: `Owner::Owner` is a constructor, never the member.
#[test]
fn zut_constructor_is_not_a_member() {
    let ctor = vec![node("ctor", NodeKind::Method, "save", "save::save", "A.java", Language::Java, 2)];
    let r = uref("caller", "save", EdgeKind::Calls.into(), "A.java", Language::Java, 2);
    let ctx = java("class Inner");
    let refs: Vec<&Node> = ctor.iter().collect();
    let search = ScopeSearch::new(&r, &refs, &ctx, ReceiverKind::Bare);
    assert!(matches!(search.in_scope("save", "save"), ControlFlow::Continue(())));
}
