//! `type_member_kinds`: the node kinds that exist only inside a type.

use shared_model::NodeKind;

/// What only exists inside a type, reachable through a receiver alone (fork `TYPE_MEMBER_KINDS`,
/// `src/resolution/name-matcher.ts:13672`).
pub const TYPE_MEMBER_KINDS: [NodeKind; 4] =
    [NodeKind::Method, NodeKind::Property, NodeKind::Field, NodeKind::EnumMember];
