// codechi:test rit
//! Cross-language gate: a target in another code family is dropped, a config or same-family target stays.

use super::gate_language_match;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn gated(ref_language: Language, target_language: Language, target_id: &str) -> bool {
    let ctx = context_of(vec![node(
        "t",
        NodeKind::Function,
        "f",
        "x::f",
        "x",
        target_language,
        1,
    )]);
    let r = uref("c", "f", EdgeKind::Calls.into(), "a", ref_language, 1);
    let result = ResolvedRef::new(&r, target_id, 0.9, ResolvedBy::ExactMatch);
    gate_language_match(Some(result), &r, &ctx).is_some()
}

#[test]
fn a_target_in_another_code_family_is_dropped() {
    assert!(!gated(Language::Typescript, Language::Python, "t"));
    assert!(!gated(Language::Swift, Language::Python, "t"));
}

#[test]
fn a_same_family_config_or_unknown_target_stays() {
    assert!(gated(Language::Typescript, Language::Vue, "t"));
    assert!(gated(Language::Python, Language::Yaml, "t"));
    assert!(gated(Language::Python, Language::Typescript, "missing"));
}

#[test]
fn nothing_in_nothing_out() {
    let ctx = context_of(vec![]);
    let r = uref("c", "f", EdgeKind::Calls.into(), "a", Language::Python, 1);
    assert!(gate_language_match(None, &r, &ctx).is_none());
}
