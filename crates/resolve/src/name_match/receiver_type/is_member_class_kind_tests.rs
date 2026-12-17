// codechi:test zut
//! Kinds whose members a receiver can be.

use super::is_member_class_kind::is_member_class_kind;
use ::shared::NodeKind;

#[test]
fn types_with_members_and_not_others() {
    for k in [
        NodeKind::Class,
        NodeKind::Struct,
        NodeKind::Interface,
        NodeKind::Enum,
    ] {
        assert!(is_member_class_kind(k), "{k:?}");
    }
    for k in [
        NodeKind::Protocol,
        NodeKind::Trait,
        NodeKind::Method,
        NodeKind::Module,
    ] {
        assert!(!is_member_class_kind(k), "{k:?}");
    }
}
