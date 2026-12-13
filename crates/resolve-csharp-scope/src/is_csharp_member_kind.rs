//! `is_csharp_member_kind`: the fork's `CSHARP_MEMBER_KINDS`.

use shared_model::NodeKind;

/// Fork `CSHARP_MEMBER_KINDS` (`name-matcher.ts:7927`): method, property, field, enum_member, constant, event. There
/// is no event kind and the C# extractor emits no event node, so the other five are listed.
pub(crate) fn is_csharp_member_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Method | NodeKind::Property | NodeKind::Field | NodeKind::EnumMember | NodeKind::Constant
    )
}

/// Fork `CSHARP_TYPE_KINDS` (`name-matcher.ts:7926`): class, interface, enum, struct, record. The C# extractor emits a
/// `record` as a class and a `record struct` as a struct (`kernel/src/csharp.rs`), so no record kind is listed.
pub fn is_csharp_type_kind(kind: NodeKind) -> bool {
    matches!(kind, NodeKind::Class | NodeKind::Interface | NodeKind::Enum | NodeKind::Struct)
}
