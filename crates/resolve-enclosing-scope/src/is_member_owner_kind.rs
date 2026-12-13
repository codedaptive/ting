//! `is_member_owner_kind`: whether a node kind declares members a call inside it can name.

use shared_model::NodeKind;

/// The fork's `MEMBER_OWNER_KINDS` (`name-matcher.ts:14202`): class, struct, interface, trait, protocol, enum, union
/// and module.
pub(crate) fn is_member_owner_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Class
            | NodeKind::Struct
            | NodeKind::Interface
            | NodeKind::Trait
            | NodeKind::Protocol
            | NodeKind::Enum
            | NodeKind::Union
            | NodeKind::Module
    )
}
