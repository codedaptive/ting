// codechi:test zut
use super::is_type_kind::is_type_kind;
use ::shared::NodeKind;

#[test]
fn types_protocols_and_aliases() {
    for kind in [
        NodeKind::Class,
        NodeKind::Struct,
        NodeKind::Enum,
        NodeKind::Interface,
        NodeKind::Protocol,
        NodeKind::TypeAlias,
    ] {
        assert!(is_type_kind(kind), "{kind:?}");
    }
    for kind in [NodeKind::Method, NodeKind::EnumMember, NodeKind::Import] {
        assert!(!is_type_kind(kind), "{kind:?}");
    }
}
