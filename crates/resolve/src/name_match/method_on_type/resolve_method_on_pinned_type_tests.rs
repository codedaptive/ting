// codechi:test rit
use super::resolve_method_on_pinned_type::resolve_method_on_pinned_type;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

fn fixture() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("a", NodeKind::Method, "info", "Logger::info", "src/a.ts", Language::Typescript, 1));
    ctx.add_node(node("b", NodeKind::Method, "info", "Logger::info", "src/b.ts", Language::Typescript, 1));
    ctx
}

// Fork name-matcher.ts:24793-24817,30699-30718: the directly declared method in the pinned file wins.
#[test]
fn zut_import_pin_pinned_method_beats_index_order() {
    let ctx = fixture();
    let r = uref("caller", "x.info", EdgeKind::Calls.into(), "src/use.ts", Language::Typescript, 3);
    let found = resolve_method_on_pinned_type("Logger", "info", &r, &ctx, &SwiftMemo::default(), 0.9, ResolvedBy::InstanceMethod, Some("src/b.ts")).unwrap();
    assert_eq!((found.target_node_id, found.confidence, found.resolved_by), ("b".into(), 0.9, ResolvedBy::InstanceMethod));
}

// Fork name-matcher.ts:24793-24817,30699-30718: a missing pin falls back to ordinary method ordering.
#[test]
fn zut_import_pin_missing_or_absent_pin_falls_back() {
    let ctx = fixture();
    let r = uref("caller", "x.info", EdgeKind::Calls.into(), "src/use.ts", Language::Typescript, 3);
    for pinned in [None, Some("src/missing.ts")] {
        let found = resolve_method_on_pinned_type("Logger", "info", &r, &ctx, &SwiftMemo::default(), 0.9, ResolvedBy::InstanceMethod, pinned).unwrap();
        assert_eq!(found.target_node_id, "a");
    }
}

// Fork name-matcher.ts:24793-24817,30699-30718: function references cannot pick between pinned duplicates.
#[test]
fn zut_import_pin_ambiguous_pinned_function_reference_is_unresolved() {
    let mut ctx = fixture();
    ctx.add_node(node("b2", NodeKind::Method, "info", "Logger::info", "src/b.ts", Language::Typescript, 2));
    let r = uref("caller", "x.info", ReferenceKind::FunctionRef, "src/use.ts", Language::Typescript, 3);
    assert!(resolve_method_on_pinned_type("Logger", "info", &r, &ctx, &SwiftMemo::default(), 0.9, ResolvedBy::InstanceMethod, Some("src/b.ts")).is_none());
}

// Fork name-matcher.ts:24793-24817,30699-30718: only a matching method on the type and in its language family is eligible.
#[test]
fn zut_import_pin_ignores_wrong_owner_and_language() {
    let mut ctx = fixture();
    ctx.add_node(node("wrong-owner", NodeKind::Method, "info", "Other::info", "src/c.ts", Language::Typescript, 1));
    ctx.add_node(node("foreign", NodeKind::Method, "info", "Logger::info", "src/c.ts", Language::Python, 1));
    let r = uref("caller", "x.info", EdgeKind::Calls.into(), "src/use.ts", Language::Typescript, 3);
    let found = resolve_method_on_pinned_type("Logger", "info", &r, &ctx, &SwiftMemo::default(), 0.9, ResolvedBy::InstanceMethod, Some("src/c.ts")).unwrap();
    assert_eq!(found.target_node_id, "a");
}
