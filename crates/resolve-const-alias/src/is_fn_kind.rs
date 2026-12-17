//! `is_fn_kind`: the fork's `FN_KINDS` (4fdda779 synth-utils.ts:9).

use ::shared_model::{Node, NodeKind};

/// A method, function or component.
pub(crate) fn is_fn_kind(n: &Node) -> bool {
    matches!(n.kind, NodeKind::Method | NodeKind::Function | NodeKind::Component)
}
