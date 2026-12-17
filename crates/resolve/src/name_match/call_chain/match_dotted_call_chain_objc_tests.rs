// codechi:test rit
//! Objective-C factory chains with and without declared return types.

use super::match_dotted_call_chain::match_dotted_call_chain;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

fn add(ctx: &mut MemoryContext, kind: NodeKind, qualified: &str) {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    ctx.add_node(node(
        qualified,
        kind,
        name,
        qualified,
        "Types.h",
        Language::Objc,
        1,
    ));
}

fn call(ctx: &MemoryContext, name: &str, language: Language) -> Option<(String, f64, ResolvedBy)> {
    let r = uref("caller", name, EdgeKind::Calls.into(), "Use.m", language, 1);
    match_dotted_call_chain(&r, ctx, &SwiftMemo::default())
        .map(|found| (found.target_node_id, found.confidence, found.resolved_by))
}

fn classes() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    add(&mut ctx, NodeKind::Class, "X");
    add(&mut ctx, NodeKind::Class, "Y");
    ctx
}

fn returning_z(ctx: &mut MemoryContext) {
    add(ctx, NodeKind::Class, "Z");
    let mut factory = node(
        "X::sharedFoo",
        NodeKind::Method,
        "sharedFoo",
        "X::sharedFoo",
        "Types.h",
        Language::Objc,
        1,
    );
    factory.return_type = Some("Z".into());
    ctx.add_node(factory);
}

#[test]
fn zut_alloc_without_return_type_resolves_on_factory_class() {
    let mut ctx = classes();
    add(&mut ctx, NodeKind::Method, "X::init");
    add(&mut ctx, NodeKind::Method, "Y::init");
    assert_eq!(
        call(&ctx, "X.alloc().init", Language::Objc),
        Some(("X::init".into(), 0.8, ResolvedBy::InstanceMethod))
    );
}

#[test]
fn zut_new_without_return_type_resolves_on_factory_class() {
    let mut ctx = classes();
    add(&mut ctx, NodeKind::Method, "X::init");
    add(&mut ctx, NodeKind::Method, "Y::init");
    assert_eq!(
        call(&ctx, "X.new().init", Language::Objc),
        Some(("X::init".into(), 0.8, ResolvedBy::InstanceMethod))
    );
}

#[test]
fn zut_arbitrary_factory_without_return_type_resolves_on_factory_class() {
    let mut ctx = classes();
    add(&mut ctx, NodeKind::Method, "X::doIt");
    add(&mut ctx, NodeKind::Method, "Y::doIt");
    assert_eq!(
        call(&ctx, "X.sharedFoo().doIt", Language::Objc),
        Some(("X::doIt".into(), 0.8, ResolvedBy::InstanceMethod))
    );
}

#[test]
fn zut_factory_class_without_method_does_not_choose_a_namesake() {
    let mut ctx = classes();
    add(&mut ctx, NodeKind::Method, "X::init");
    assert_eq!(call(&ctx, "Y.alloc().init", Language::Objc), None);
}

#[test]
fn zut_lowercase_factory_class_has_no_fallback() {
    let mut ctx = classes();
    add(&mut ctx, NodeKind::Method, "X::init");
    add(&mut ctx, NodeKind::Class, "x");
    add(&mut ctx, NodeKind::Method, "x::init");
    assert_eq!(call(&ctx, "x.alloc().init", Language::Objc), None);
}

#[test]
fn zut_non_objc_reference_has_no_objc_factory_fallback() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node(
        "X",
        NodeKind::Class,
        "X",
        "X",
        "Types.java",
        Language::Java,
        1,
    ));
    ctx.add_node(node(
        "X::init",
        NodeKind::Method,
        "init",
        "X::init",
        "Types.java",
        Language::Java,
        1,
    ));
    assert_eq!(call(&ctx, "X.alloc().init", Language::Java), None);
}

#[test]
fn zut_declared_return_type_without_method_does_not_fall_back_to_factory_class() {
    let mut ctx = classes();
    add(&mut ctx, NodeKind::Method, "X::init");
    returning_z(&mut ctx);
    assert_eq!(call(&ctx, "X.sharedFoo().init", Language::Objc), None);
}

#[test]
fn zut_declared_return_type_resolves_its_method_at_original_confidence() {
    let mut ctx = classes();
    add(&mut ctx, NodeKind::Method, "X::doIt");
    returning_z(&mut ctx);
    add(&mut ctx, NodeKind::Method, "Z::doIt");
    assert_eq!(
        call(&ctx, "X.sharedFoo().doIt", Language::Objc),
        Some(("Z::doIt".into(), 0.85, ResolvedBy::InstanceMethod))
    );
}

#[test]
fn zut_factory_class_inherits_method_from_supertype() {
    let mut ctx = classes();
    add(&mut ctx, NodeKind::Class, "Base");
    add(&mut ctx, NodeKind::Method, "Base::init");
    add(&mut ctx, NodeKind::Method, "Y::init");
    ctx.record_supertype("X", "Base");
    assert_eq!(
        call(&ctx, "X.alloc().init", Language::Objc),
        Some(("Base::init".into(), 0.8, ResolvedBy::InstanceMethod))
    );
}

#[test]
fn zut_objc_bare_inner_call_is_not_a_factory_chain() {
    let mut ctx = classes();
    add(&mut ctx, NodeKind::Method, "X::init");
    assert_eq!(call(&ctx, "X().init", Language::Objc), None);
}
