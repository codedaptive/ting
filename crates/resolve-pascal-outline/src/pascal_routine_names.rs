//! `pascal_routine_names`: every Pascal routine's name, lowercased.

use std::collections::HashSet;

use resolve_base_model::context::ResolutionContext;

use crate::is_routine::is_routine;
use crate::pascal_name_index::pascal_name_index;
use crate::pascal_memo::PascalMemo;

/// The lowercased names of the project's Pascal methods and functions, read once per run from the name index (the
/// fork's `routineNames`, pascal-scope.ts:667-675).
pub fn pascal_routine_names<'m>(ctx: &dyn ResolutionContext, memo: &'m PascalMemo) -> &'m HashSet<String> {
    memo.routine_names.get_or_init(|| {
        pascal_name_index(ctx, memo)
            .iter()
            .filter(|(_, nodes)| nodes.iter().any(is_routine))
            .map(|(name, _)| name.clone())
            .collect()
    })
}
