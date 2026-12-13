//! `has_any_possible_match_ignoring_case`: the pre-filter for a language whose names ignore case.

use resolve_base_model::context::ResolutionContext;

fn known(name: &str, ctx: &dyn ResolutionContext) -> bool {
    !name.is_empty() && !ctx.shared_nodes_by_lower_name(name).is_empty()
}

/// Whether some node carries the name, or any non-empty part of it split on `::`, `->` or `.`, ASCII case aside
/// (fork `hasAnyPossibleMatchIgnoringCase`, index.ts:1362-1373, answered by `shared_nodes_by_lower_name`):
/// `formatprice` finds `FormatPrice`, `win32.swp_nosize` finds `SWP_NOSIZE`.
pub fn has_any_possible_match_ignoring_case(name: &str, ctx: &dyn ResolutionContext) -> bool {
    known(name, ctx)
        || name
            .split("::")
            .flat_map(|part| part.split("->"))
            .flat_map(|part| part.split('.'))
            .any(|part| known(part, ctx))
}
