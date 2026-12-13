//! `is_nested_routine`: whether a node is a Pascal routine nested in another.

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node, NodeKind};

use resolve_pascal_outline::{PascalMemo, is_routine};

/// Whether the node is a Pascal function whose qualified name's owner (`TFoo::Bar` for `TFoo::Bar::Inner`) is a
/// Pascal routine: one no code outside the routine it is nested in can call (the fork's `isNestedRoutine`,
/// pascal-scope.ts:412-429). Each owner's answer is kept for the run.
pub(crate) fn is_nested_routine(node: &Node, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> bool {
    if node.kind != NodeKind::Function || node.language != Language::Pascal {
        return false;
    }
    let Some(cut) = node.qualified_name.rfind("::") else {
        return false;
    };
    let outer = &node.qualified_name[..cut];
    let hit = memo.routine_qns.borrow().get(outer).copied();
    if let Some(hit) = hit {
        return hit;
    }
    let routine =
        ctx.get_nodes_by_qualified_name(outer).iter().any(|n| n.language == Language::Pascal && is_routine(n));
    memo.routine_qns.borrow_mut().insert(outer.to_string(), routine);
    routine
}
