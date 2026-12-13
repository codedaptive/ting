//! `is_value`: the fork's `isValue` (4fdda779 const-alias-synthesizer.ts:230).

use ::shared::{Node, NodeKind};

/// A constant or variable.
pub(crate) fn is_value(n: &Node) -> bool {
    matches!(n.kind, NodeKind::Constant | NodeKind::Variable)
}
