// codechi:test zit
//! Which node kinds an inheritance edge may target.

use super::is_supertype_target;
use crate::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn target(kind: NodeKind, language: Language) -> bool {
    is_supertype_target(&node("n", kind, "X", "a::X", "a", language, 1))
}

#[test]
fn types_and_modules_can_be_supertypes() {
    for kind in [
        NodeKind::Class,
        NodeKind::Struct,
        NodeKind::Interface,
        NodeKind::Trait,
        NodeKind::Protocol,
        NodeKind::Enum,
        NodeKind::Union,
        NodeKind::TypeAlias,
        NodeKind::Component,
        NodeKind::Module,
        NodeKind::Namespace,
    ] {
        assert!(target(kind, Language::Ruby), "{kind}");
    }
}

#[test]
fn members_and_values_cannot() {
    for kind in [
        NodeKind::EnumMember,
        NodeKind::Method,
        NodeKind::Function,
        NodeKind::Variable,
        NodeKind::Import,
    ] {
        assert!(!target(kind, Language::Rust), "{kind}");
    }
}

#[test]
fn a_scala_module_is_a_value_not_a_supertype() {
    assert!(!target(NodeKind::Module, Language::Scala));
    assert!(target(NodeKind::Class, Language::Scala));
}
