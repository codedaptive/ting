// codechi:test rit
//! Fork `name-matcher.ts:5175-5177`: a method, or an owned function.

use super::is_dart_member::is_dart_member;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn member(kind: NodeKind, qualified: &str) -> bool {
    is_dart_member(&node("n", kind, "emit", qualified, "a.dart", Language::Dart, 1))
}

#[test]
fn a_method_is_a_member_owned_or_not() {
    assert!(member(NodeKind::Method, "Cubit::emit"));
    assert!(member(NodeKind::Method, "emit"));
}

#[test]
fn a_function_is_a_member_only_when_owned() {
    assert!(member(NodeKind::Function, "Emittable::emit"));
    assert!(!member(NodeKind::Function, "emit"));
}

#[test]
fn a_field_is_no_member() {
    assert!(!member(NodeKind::Field, "Cubit::emit"));
}
