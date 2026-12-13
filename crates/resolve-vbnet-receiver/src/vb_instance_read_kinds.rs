//! `VB_INSTANCE_READ_KINDS`: what a VB.NET read through a value names.

use shared_model::NodeKind;

/// What a read through a value names: a field, property, constant or variable of its type, or a method it runs (fork
/// `VB_INSTANCE_READ_KINDS`, vbnet-receivers.ts:1420-1421: `VB_VALUE_KINDS` and `method`).
pub const VB_INSTANCE_READ_KINDS: [NodeKind; 5] =
    [NodeKind::Field, NodeKind::Property, NodeKind::Constant, NodeKind::Variable, NodeKind::Method];
