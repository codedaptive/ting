//! `is_member_class_kind`: a kind whose members a receiver can be.

use shared_model::NodeKind;

/// Class, struct, interface or enum (fork `MEMBER_CLASS_KINDS`; the fork's `record` has no node kind here).
pub(crate) fn is_member_class_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Class | NodeKind::Struct | NodeKind::Interface | NodeKind::Enum
    )
}
