// codechi:test rit
use super::resolve_swiftui::resolve_swiftui;
use ::resolve_base::context::MemoryContext;
use crate::frameworks::test_support::reference;
use crate::frameworks::test_support::target;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn view_structs_precede_models_and_classes_take_the_model_fallback() {
    for (kind, confidence) in [(NodeKind::Struct, 0.85), (NodeKind::Class, 0.7)] {
        let mut ctx = MemoryContext::default();
        ctx.add_node(target("HomeView", kind, "App/Views/Home.swift"));
        let mut r = reference("HomeView");
        assert_eq!(resolve_swiftui(&r, &ctx).unwrap().confidence, confidence);
        r.language = Language::Objc;
        assert!(resolve_swiftui(&r, &ctx).is_none());
    }
}

fn model_confidence(name: &str) -> Option<f64> {
    let mut ctx = MemoryContext::default();
    ctx.add_node(target(name, NodeKind::Struct, "App/Models/Model.swift"));
    resolve_swiftui(&reference(name), &ctx).map(|result| result.confidence)
}

#[test]
fn zut_regex_pin_single_capital_is_not_a_model() {
    assert_eq!(model_confidence("A"), None);
}

#[test]
fn zut_regex_pin_two_ascii_letters_are_a_model() {
    assert_eq!(model_confidence("Ab"), Some(0.7));
}

#[test]
fn zut_regex_pin_digit_is_not_a_model() {
    assert_eq!(model_confidence("Foo1"), None);
}

#[test]
fn zut_regex_pin_underscore_is_not_a_model() {
    assert_eq!(model_confidence("Foo_Bar"), None);
}

#[test]
fn zut_regex_pin_non_ascii_body_is_not_a_model() {
    assert_eq!(model_confidence("Föo"), None);
}

#[test]
fn zut_regex_pin_non_ascii_initial_is_not_a_model() {
    assert_eq!(model_confidence("Éclair"), None);
}

#[test]
fn zut_regex_pin_lowercase_initial_is_not_a_model() {
    assert_eq!(model_confidence("foo"), None);
}

#[test]
fn zut_regex_pin_trailing_newline_is_not_a_model() {
    assert_eq!(model_confidence("Foo\n"), None);
}
