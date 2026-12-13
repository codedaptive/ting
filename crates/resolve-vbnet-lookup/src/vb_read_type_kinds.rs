//! `VB_READ_TYPE_KINDS`: the VB.NET types a value is read through.

use shared_model::NodeKind;

/// The types a value is read through: those a shared call is made on, and an `Enum` (fork `VB_READ_TYPE_KINDS`,
/// vbnet-receivers.ts:1410-1411).
pub const VB_READ_TYPE_KINDS: [NodeKind; 4] =
    [NodeKind::Class, NodeKind::Struct, NodeKind::Interface, NodeKind::Enum];
