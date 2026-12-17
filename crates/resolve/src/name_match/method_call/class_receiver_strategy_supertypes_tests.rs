// codechi:test rit
//! Inherited methods reached through a class receiver.

use crate::name_match::ExactNameMemo;
use super::class_receiver_strategy::class_receiver_strategy;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

// Fork name-matcher.ts:23160-23162, 25153-25163, 31104-31109.
fn reached(source: &str, language: Language, base: &str, child: &str) -> Option<(String, f64, ResolvedBy)> {
    let mut ctx = MemoryContext::default();
    let file = "src/a.js";
    ctx.add_file(file, source);
    ctx.add_node(node("base", NodeKind::Class, base, base, file, language, 1));
    ctx.add_node(node("copy", NodeKind::Method, "copy", &format!("{base}::copy"), file, language, 1));
    ctx.add_node(node("child", NodeKind::Class, child, child, file, language, 2));
    let r = uref("call", "copy", EdgeKind::Calls.into(), file, language, 3);
    class_receiver_strategy(child, "copy", &r, &ctx, &ExactNameMemo::default()).map(|m| {
        (ctx.get_node_by_id(&m.target_node_id).unwrap().qualified_name, m.confidence, m.resolved_by)
    })
}

#[test]
fn zut_js_supertypes_class_receiver_inherits_copy() {
    assert_eq!(
        reached("class Lr { copy(e) {} }\nclass Fc extends Lr {}", Language::Javascript, "Lr", "Fc"),
        Some(("Lr::copy".into(), 0.85, ResolvedBy::QualifiedName))
    );
}

#[test]
fn zut_js_supertypes_class_receiver_inherits_generic_base() {
    assert_eq!(
        reached("class A<T> { copy(e: T) {} }\nclass B<T> extends A<T> {}", Language::Typescript, "A", "B"),
        Some(("A::copy".into(), 0.85, ResolvedBy::QualifiedName))
    );
}
