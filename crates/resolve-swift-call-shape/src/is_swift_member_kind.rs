//! `is_swift_member_kind`: is a node kind one a Swift member is indexed as?

use shared_model::NodeKind;

/// Whether `kind` is one a Swift member is indexed as (fork `SWIFT_MEMBER_KINDS`): a method, property, field or case.
pub(crate) fn is_swift_member_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Method | NodeKind::Property | NodeKind::Field | NodeKind::EnumMember
    )
}
