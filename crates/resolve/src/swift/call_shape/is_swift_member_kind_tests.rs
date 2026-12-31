// codechi:test zut
use super::is_swift_member_kind::is_swift_member_kind;
use ::shared::NodeKind;

#[test]
fn members_are_methods_properties_fields_and_cases() {
    for kind in [
        NodeKind::Method,
        NodeKind::Property,
        NodeKind::Field,
        NodeKind::EnumMember,
    ] {
        assert!(is_swift_member_kind(kind), "{kind:?}");
    }
    for kind in [NodeKind::Function, NodeKind::Class, NodeKind::Variable] {
        assert!(!is_swift_member_kind(kind), "{kind:?}");
    }
}
