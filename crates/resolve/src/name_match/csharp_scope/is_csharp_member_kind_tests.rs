// codechi:test zut
//! Fork `CSHARP_MEMBER_KINDS` (`name-matcher.ts:7927`).

use super::is_csharp_member_kind::is_csharp_member_kind;
use ::shared::NodeKind;

#[test]
fn csharp_member_kinds_are_the_fork_list_but_event() {
    for kind in [NodeKind::Method, NodeKind::Property, NodeKind::Field, NodeKind::EnumMember, NodeKind::Constant] {
        assert!(is_csharp_member_kind(kind), "{kind:?}");
    }
    for kind in [NodeKind::Class, NodeKind::Function, NodeKind::Variable, NodeKind::Parameter] {
        assert!(!is_csharp_member_kind(kind), "{kind:?}");
    }
}
