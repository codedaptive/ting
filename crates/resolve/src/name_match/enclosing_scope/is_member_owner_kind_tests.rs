// codechi:test zut
use super::is_member_owner_kind::is_member_owner_kind;
use ::shared::NodeKind;

// Fork name-matcher.ts:14202.
#[test]
fn zut_owner_kinds() {
    for kind in [
        NodeKind::Class,
        NodeKind::Struct,
        NodeKind::Interface,
        NodeKind::Trait,
        NodeKind::Protocol,
        NodeKind::Enum,
        NodeKind::Union,
        NodeKind::Module,
    ] {
        assert!(is_member_owner_kind(kind), "{kind:?}");
    }
}

#[test]
fn zut_other_kinds() {
    for kind in [NodeKind::Function, NodeKind::Method, NodeKind::Namespace, NodeKind::TypeAlias, NodeKind::File] {
        assert!(!is_member_owner_kind(kind), "{kind:?}");
    }
}
