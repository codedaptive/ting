//! `is_routine`: whether a node is a routine.

use shared_model::{Node, NodeKind};

/// A method or a function (the fork's `isRoutine`, pascal-scope.ts:339-341).
pub fn is_routine(node: &Node) -> bool {
    matches!(node.kind, NodeKind::Method | NodeKind::Function)
}
