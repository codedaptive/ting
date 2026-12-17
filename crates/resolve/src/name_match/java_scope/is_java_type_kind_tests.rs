// codechi:test zut
//! The Java type kinds of fork `name-matcher.ts:4987`.

use super::is_java_type_kind::is_java_type_kind;
use ::shared::NodeKind;

#[test]
fn the_forks_type_kinds_are_java_types() {
    for kind in [NodeKind::Class, NodeKind::Interface, NodeKind::Enum, NodeKind::Struct, NodeKind::Trait] {
        assert!(is_java_type_kind(kind), "{kind:?}");
    }
}

#[test]
fn members_and_other_declarations_are_not_java_types() {
    for kind in [NodeKind::Method, NodeKind::Function, NodeKind::Field, NodeKind::Protocol, NodeKind::Module] {
        assert!(!is_java_type_kind(kind), "{kind:?}");
    }
}
