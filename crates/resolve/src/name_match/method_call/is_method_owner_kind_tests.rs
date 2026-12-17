// codechi:test rit
//! Nodes that own methods.

use super::is_method_owner_kind::is_method_owner_kind;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn of(kind: NodeKind, language: Language) -> bool {
    is_method_owner_kind(&node("n", kind, "N", "N", "a", language, 1))
}

#[test]
fn classes_structs_unions_interfaces_and_a_scala_object() {
    for k in [
        NodeKind::Class,
        NodeKind::Struct,
        NodeKind::Union,
        NodeKind::Interface,
    ] {
        assert!(of(k, Language::Swift), "{k:?}");
    }
    assert!(of(NodeKind::Module, Language::Scala));
    assert!(!of(NodeKind::Module, Language::Swift));
    assert!(!of(NodeKind::Enum, Language::Swift));
    assert!(!of(NodeKind::Protocol, Language::Swift));
    assert!(!of(NodeKind::Trait, Language::Rust));
}
