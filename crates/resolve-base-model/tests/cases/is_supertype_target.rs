//! Which node kinds an inheritance edge may target.

use resolve_base_model::types::is_supertype_target;
use resolve_base_model::test_support::node;
use ::shared_model::Language;
use ::shared_model::NodeKind;

fn target(kind: NodeKind, language: Language) -> bool {
    is_supertype_target(&node("n", kind, "X", "a::X", "a", language, 1))
}

#[test]
fn supertypes_exclude_values_including_scala_objects() {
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
    for kind in [
        NodeKind::EnumMember,
        NodeKind::Method,
        NodeKind::Function,
        NodeKind::Variable,
        NodeKind::Import,
    ] {
        assert!(!target(kind, Language::Rust), "{kind}");
    }
    assert!(!target(NodeKind::Module, Language::Scala));
    assert!(target(NodeKind::Class, Language::Scala));
}
