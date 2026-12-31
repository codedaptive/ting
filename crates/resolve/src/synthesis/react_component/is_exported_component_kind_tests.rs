// codechi:test zut
use super::is_exported_component_kind::is_exported_component_kind;
use ::shared::NodeKind;

// EXPORTED_COMPONENT_KINDS, 4fdda779 frameworks/react.ts:519: function, component, class, constant, variable.

#[test]
fn declarations_and_values() {
    for kind in [
        NodeKind::Function,
        NodeKind::Component,
        NodeKind::Class,
        NodeKind::Constant,
        NodeKind::Variable,
    ] {
        assert!(is_exported_component_kind(kind), "{kind:?}");
    }
}

#[test]
fn methods_and_files_are_not() {
    assert!(!is_exported_component_kind(NodeKind::Method));
    assert!(!is_exported_component_kind(NodeKind::File));
}
