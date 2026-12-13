//! `nested_routine_in_scope`: the routine nested where a bare Pascal name is used that the name names.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, UnresolvedRef};
use shared_model::{Language, Node, NodeKind};

use crate::declared_forward::declared_forward;
use crate::is_nested_routine::is_nested_routine;
use resolve_pascal_outline::{PascalMemo, ScopeFound, is_routine, pascal_named};
use resolve_pascal_types::owner_of;

/// Confidence of a nested routine found in scope (pascal-scope.ts:381).
const NESTED_CONFIDENCE: f64 = 0.95;

/// The routine named `lower` nested in the calling routine or in one around it (`procedure Inner;` between
/// `procedure TFoo.Bar;` and its `begin`, `TFoo::Bar::Inner`), found by exact match: the innermost one declared above
/// the call, or declared `forward` above it (see `declared_forward`), the first declared of those that tie. It comes
/// before anything of the class or the unit. `None` when none is, or the reference does not come from a Pascal
/// routine (the fork's `nestedRoutineInScope`, pascal-scope.ts:349-385).
pub(crate) fn nested_routine_in_scope(
    lower: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<ScopeFound> {
    let named = pascal_named(lower, ctx, memo);
    // Most names no nested routine has: settled before any other lookup.
    if !named.iter().any(|n| n.kind == NodeKind::Function && n.qualified_name.contains("::")) {
        return None;
    }
    let key = format!("{}|{lower}", r.from_node_id);
    let hit = memo.nested_in_scope.borrow().get(&key).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let found = routine_node(&r.from_node_id, ctx, memo)
        .filter(|caller| caller.language == Language::Pascal)
        .and_then(|caller| innermost(named, &caller, r, ctx, memo))
        .map(|node| ScopeFound { node, resolved_by: ResolvedBy::ExactMatch, confidence: NESTED_CONFIDENCE });
    memo.nested_in_scope.borrow_mut().insert(key, found.clone());
    found
}

/// Of `named`, the nested routine of the caller's file in scope at the reference with the longest owner.
fn innermost(named: &[Node], caller: &Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Option<Node> {
    let chain = caller.qualified_name.to_lowercase();
    let mut best: Option<(&Node, usize)> = None;
    for n in named {
        if n.file_path != caller.file_path || !is_nested_routine(n, ctx, memo) {
            continue;
        }
        if n.start_line > r.line && !declared_forward(n, r.line, ctx) {
            continue;
        }
        let outer = owner_of(n);
        // Nested in the caller, or in a routine the caller is nested in.
        if chain != outer && !chain.starts_with(&format!("{outer}::")) {
            continue;
        }
        let better = best.is_none_or(|(b, depth)| outer.len() > depth || (outer.len() == depth && n.start_line < b.start_line));
        if better {
            best = Some((n, outer.len()));
        }
    }
    best.map(|(n, _)| n.clone())
}

/// The routine a reference comes from, `None` when it comes from a file or anything else (the fork's `routineNode`,
/// pascal-scope.ts:431-439).
fn routine_node(id: &str, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Option<Node> {
    let hit = memo.routine_nodes.borrow().get(id).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let routine = ctx.get_node_by_id(id).filter(is_routine);
    memo.routine_nodes.borrow_mut().insert(id.to_string(), routine.clone());
    routine
}
