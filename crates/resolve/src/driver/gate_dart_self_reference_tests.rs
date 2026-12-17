// codechi:test rit
use super::gate_dart_self_reference::gate_dart_self_reference;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::{EdgeKind, Language};

fn gate(from: &str, target: &str, edge: EdgeKind, language: Language) -> Option<String> {
    let r = uref(from, "Node", edge.into(), "node.dart", language, 2);
    let found = ResolvedRef::new(&r, target, 0.9, ResolvedBy::ExactMatch);
    gate_dart_self_reference(Some(found), &r).map(|m| m.target_node_id)
}

/// Fork index.ts:1633-1636, #2327: a Dart reference to its own source is dropped.
#[test]
fn zut_dart_reference_to_its_source_is_dropped() {
    assert_eq!(gate("node", "node", EdgeKind::References, Language::Dart), None);
}

/// Fork index.ts:1636: only a target equal to the source is dropped.
#[test]
fn zut_dart_reference_to_another_node_passes() {
    assert_eq!(gate("other", "node", EdgeKind::References, Language::Dart).as_deref(), Some("node"));
}

/// Fork index.ts:1635: only `references` are gated.
#[test]
fn zut_dart_call_to_its_source_passes() {
    assert_eq!(gate("node", "node", EdgeKind::Calls, Language::Dart).as_deref(), Some("node"));
}

/// Fork index.ts:1635: the gate is Dart-only.
#[test]
fn zut_java_reference_to_its_source_passes() {
    assert_eq!(gate("node", "node", EdgeKind::References, Language::Java).as_deref(), Some("node"));
}

/// No answer stays no answer.
#[test]
fn zut_nothing_stays_nothing() {
    let r = uref("node", "Node", EdgeKind::References.into(), "node.dart", Language::Dart, 2);
    assert!(gate_dart_self_reference(None, &r).is_none());
}
