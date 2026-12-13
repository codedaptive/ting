//! `match_pascal_system_call`: the declaration that shadows a System unit's name at a bare Pascal call.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};

use resolve_pascal_types::class_of_call;
use crate::declaration_in_scope::declaration_in_scope;
use resolve_pascal_routines::declared_under_condition;
use resolve_pascal_outline::{PascalMemo, is_data_kind};
use crate::is_procedural_data::is_procedural_data;

/// The declaration the call's scope reaches first (see `declaration_in_scope`), linked with its strategy and
/// confidence; `None`, the System unit's, when there is none, when it is data that holds no routine (see
/// `is_procedural_data`), or when it is the unit's own and declared under a condition (see
/// `declared_under_condition`), which stands in for compilers without the name (the fork's `matchPascalSystemCall`,
/// pascal-scope.ts:154-171).
pub(crate) fn match_pascal_system_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<ResolvedRef> {
    let decl =
        declaration_in_scope(&r.reference_name.to_lowercase(), class_of_call(r, ctx, memo).as_ref(), r, ctx, memo)?;
    if is_data_kind(decl.node.kind) && !is_procedural_data(&decl.node, ctx, memo) {
        return None;
    }
    if !decl.node.qualified_name.contains("::") && declared_under_condition(&decl.node, ctx) {
        return None;
    }
    Some(ResolvedRef::new(r, &decl.node.id, decl.confidence, decl.resolved_by))
}
