//! `match_pascal_nested_call`: the routine a bare Pascal call reaches where routines nest.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};

use resolve_pascal_types::class_of_call;
use crate::declaration_in_scope::declaration_in_scope;
use resolve_pascal_outline::{PascalMemo, ScopeFound, is_data_kind, is_routine};
use crate::is_nested_routine::is_nested_routine;
use crate::is_procedural_data::is_procedural_data;
use crate::nested_routine_in_scope::nested_routine_in_scope;

/// The routine nested where the call is that its name names (see `nested_routine_in_scope`); else, made inside a
/// nested routine, the declaration its scope reaches first (see `declaration_in_scope`) when that is a routine or data
/// holding one; linked with its strategy and confidence. `None` otherwise (the fork's `matchPascalNestedCall`,
/// pascal-scope.ts:441-462). `r` must be a bare Pascal `calls` reference (see `is_bare_call`): the fork checks that
/// here (pascal-scope.ts:450); the port's one caller, `pascal_built_in_answer`, passes no other.
pub(crate) fn match_pascal_nested_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<ResolvedRef> {
    let lower = r.reference_name.to_lowercase();
    let found = nested_routine_in_scope(&lower, r, ctx, memo).or_else(|| from_nested_routine(&lower, r, ctx, memo))?;
    Some(ResolvedRef::new(r, &found.node.id, found.confidence, found.resolved_by))
}

/// What a call made inside a nested routine reaches in its scope, when that runs.
fn from_nested_routine(lower: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Option<ScopeFound> {
    let caller = ctx.get_node_by_id(&r.from_node_id).filter(is_routine)?;
    if !is_nested_routine(&caller, ctx, memo) {
        return None;
    }
    declaration_in_scope(lower, class_of_call(r, ctx, memo).as_ref(), r, ctx, memo)
        .filter(|d| is_routine(&d.node) || (is_data_kind(d.node.kind) && is_procedural_data(&d.node, ctx, memo)))
}
