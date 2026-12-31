// codechi:test zut
//! Fork `CSHARP_TYPE_KINDS` (`name-matcher.ts:7926`).

use super::is_csharp_type_kind::is_csharp_type_kind;
use ::shared::NodeKind;

#[test]
fn csharp_type_kinds_are_class_interface_enum_struct() {
    for kind in [NodeKind::Class, NodeKind::Interface, NodeKind::Enum, NodeKind::Struct] {
        assert!(is_csharp_type_kind(kind), "{kind:?}");
    }
    for kind in [NodeKind::Method, NodeKind::Trait, NodeKind::TypeAlias, NodeKind::Component, NodeKind::Namespace] {
        assert!(!is_csharp_type_kind(kind), "{kind:?}");
    }
}
