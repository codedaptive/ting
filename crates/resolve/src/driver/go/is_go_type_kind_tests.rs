// codechi:test zut
use super::is_go_type_kind;
use ::shared::NodeKind;

#[test]
fn only_go_type_declaration_kinds_are_types() {
    // Fork name-matcher.ts:25881.
    for &kind in NodeKind::ALL {
        assert_eq!(is_go_type_kind(kind), matches!(kind, NodeKind::Struct | NodeKind::Interface | NodeKind::TypeAlias), "{kind:?}");
    }
}
