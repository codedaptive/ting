//! A project's SvelteKit route table (fork frameworks/sveltekit-router.ts:75-106).

use crate::sveltekit_route_nodes::sveltekit_route_nodes;
use crate::sveltekit_table_of::sveltekit_table_of;
use resolve_framework_route_table::RootedRouteTable;
use ::resolve_base_model::context::ResolutionContext;

/// The `+page.svelte` routes of `ctx`, split by app root. Built afresh on each call; the resolver keeps its own
/// cached copy (`cached_sveltekit_table`).
pub fn sveltekit_table(ctx: &dyn ResolutionContext) -> RootedRouteTable {
    sveltekit_table_of(&sveltekit_route_nodes(ctx))
}
