//! `local_search_start`: the first line searched for a navigation call's local (fork frameworks/sveltekit-router.ts:
//! 159-160 and vue-router.ts:531-532), shared by the SvelteKit and Vue Router resolvers.

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::UnresolvedRef;

/// How far above the call its local is looked for when the enclosing node is unknown.
const LOCAL_LOOKBACK_LINES: u32 = 40;

/// The 1-based start line of the node enclosing `r` when it is in `r`'s own file; otherwise
/// [`LOCAL_LOOKBACK_LINES`] above the call, floored at line 1.
pub fn local_search_start(ctx: &dyn ResolutionContext, r: &UnresolvedRef) -> u32 {
    ctx.get_node_by_id(&r.from_node_id)
        .filter(|enclosing| enclosing.file_path == r.file_path)
        .map_or(r.line.saturating_sub(LOCAL_LOOKBACK_LINES).max(1), |enclosing| enclosing.start_line)
}
