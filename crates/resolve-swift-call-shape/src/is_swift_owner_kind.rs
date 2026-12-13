//! `is_swift_owner_kind`: can a Swift node of this kind have members?

use shared_model::NodeKind;

/// The Swift declarations a member hangs off (fork `SWIFT_TYPE_KINDS`): types, protocols, and extensions (extracted as
/// classes).
pub(crate) fn is_swift_owner_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Class | NodeKind::Struct | NodeKind::Enum | NodeKind::Interface
    )
}
