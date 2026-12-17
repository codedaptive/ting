// codechi:test rit
//! Fork `name-matcher.ts:5185-5187, 32375`: an owned Dart enum constant, variable, constant, field or property.

use super::is_dart_type_value::is_dart_type_value;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn value(kind: NodeKind, qualified: &str, language: Language) -> bool {
    is_dart_type_value(&node("n", kind, "info", qualified, "a.dart", language, 1))
}

#[test]
fn owned_values_are_type_values() {
    for kind in [NodeKind::EnumMember, NodeKind::Variable, NodeKind::Constant, NodeKind::Field, NodeKind::Property] {
        assert!(value(kind, "LinterRuleState::info", Language::Dart), "{kind:?}");
    }
}

#[test]
fn a_top_level_value_is_not() {
    assert!(!value(NodeKind::Constant, "info", Language::Dart));
}

#[test]
fn a_method_or_another_language_is_not() {
    assert!(!value(NodeKind::Method, "Logger::info", Language::Dart));
    assert!(!value(NodeKind::EnumMember, "LinterRuleState::info", Language::Kotlin));
}
