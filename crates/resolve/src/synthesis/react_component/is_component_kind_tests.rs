// codechi:test zut
use super::is_component_kind::is_component_kind;
use ::shared::NodeKind;

// COMPONENT_KINDS, 4fdda779 frameworks/react.ts:2391: component, function, class.

#[test]
fn rendering_kinds() {
    assert!(is_component_kind(NodeKind::Component));
    assert!(is_component_kind(NodeKind::Function));
    assert!(is_component_kind(NodeKind::Class));
}

#[test]
fn values_and_methods_are_not() {
    assert!(!is_component_kind(NodeKind::Constant));
    assert!(!is_component_kind(NodeKind::Variable));
    assert!(!is_component_kind(NodeKind::Method));
}
