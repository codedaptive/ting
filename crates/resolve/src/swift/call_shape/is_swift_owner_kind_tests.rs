// codechi:test zut
use super::is_swift_owner_kind::is_swift_owner_kind;
use ::shared::NodeKind;

#[test]
fn owners_are_types_and_protocols() {
    for kind in [
        NodeKind::Class,
        NodeKind::Struct,
        NodeKind::Enum,
        NodeKind::Interface,
    ] {
        assert!(is_swift_owner_kind(kind), "{kind:?}");
    }
    for kind in [NodeKind::Method, NodeKind::Function, NodeKind::TypeAlias] {
        assert!(!is_swift_owner_kind(kind), "{kind:?}");
    }
}
