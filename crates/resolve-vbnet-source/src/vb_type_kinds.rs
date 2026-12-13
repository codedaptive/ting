//! `VB_TYPE_KINDS`: the VB.NET type nodes a member can belong to.

use shared_model::NodeKind;

/// The VB.NET type nodes a member can belong to, a `Module` being indexed as a class (fork `VB_TYPE_KINDS`,
/// vbnet-receivers.ts:92-93).
pub const VB_TYPE_KINDS: [NodeKind; 3] = [NodeKind::Class, NodeKind::Struct, NodeKind::Interface];
