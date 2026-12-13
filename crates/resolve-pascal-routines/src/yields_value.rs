//! `yields_value`: whether a Pascal routine gives a value.

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use crate::routine_keyword::routine_keyword;
use resolve_pascal_outline::PascalMemo;

/// Whether the routine has a non-empty return type, or is declared `function` or `constructor` rather than a
/// procedure (the fork's `yieldsValue`, pascal-scope.ts:1230-1235).
pub fn yields_value(routine: &Node, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> bool {
    routine.return_type.as_deref().is_some_and(|t| !t.is_empty())
        || matches!(routine_keyword(routine, ctx, memo), Some("function" | "constructor"))
}
