// codechi:test rit
use super::gate_define_target::gate_define_target;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

fn gate(kind: NodeKind, signature: &str, edge: EdgeKind, language: Language) -> Option<String> {
    let mut target = node("target", kind, "FOO", "FOO", "defs.h", language, 1);
    target.signature = Some(signature.into());
    let ctx = context_of(vec![target]);
    let r = uref("caller", "FOO", edge.into(), "main.c", language, 3);
    let found = ResolvedRef::new(&r, "target", 0.9, ResolvedBy::ExactMatch);
    gate_define_target(Some(found), &r, &ctx).map(|m| m.target_node_id)
}

/// Fork index.ts:4380-4382: a call answered by a define constant is dropped.
#[test]
fn call_to_define_is_dropped() {
    assert_eq!(gate(NodeKind::Constant, "#define FOO(x) x", EdgeKind::Calls, Language::C), None);
}

/// Fork index.ts:4380-4382: the gate has no language test, so another language's call to a define is dropped too.
#[test]
fn call_from_another_language_to_define_is_dropped() {
    assert_eq!(gate(NodeKind::Constant, "#define FOO 1", EdgeKind::Calls, Language::Python), None);
}

/// Fork index.ts:4380: only `calls` answers are gated.
#[test]
fn reference_to_define_passes() {
    assert_eq!(gate(NodeKind::Constant, "#define FOO 1", EdgeKind::References, Language::C).as_deref(), Some("target"));
}

/// Fork index.ts:4382: a constant without a define signature, or a function, passes.
#[test]
fn call_to_other_targets_passes() {
    assert_eq!(gate(NodeKind::Constant, "static const int FOO = 1", EdgeKind::Calls, Language::C).as_deref(), Some("target"));
    assert_eq!(gate(NodeKind::Function, "#define FOO(x) x", EdgeKind::Calls, Language::C).as_deref(), Some("target"));
}

/// Fork index.ts:4381-4382: a target the context does not hold is not a define; no answer stays no answer.
#[test]
fn missing_target_and_no_answer() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "FOO", EdgeKind::Calls.into(), "main.c", Language::C, 3);
    let found = ResolvedRef::new(&r, "absent", 0.9, ResolvedBy::ExactMatch);
    assert_eq!(gate_define_target(Some(found), &r, &ctx).map(|m| m.target_node_id).as_deref(), Some("absent"));
    assert_eq!(gate_define_target(None, &r, &ctx), None);
}
