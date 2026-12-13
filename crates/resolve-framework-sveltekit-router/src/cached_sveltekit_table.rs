//! The resolver's SvelteKit route table, rebuilt only when the routes change (fork
//! frameworks/sveltekit-router.ts:75-80).

use crate::sveltekit_route_nodes::sveltekit_route_nodes;
use crate::sveltekit_table_of::sveltekit_table_of;
use crate::sveltekit_router_framework::SveltekitRouterFramework;
use resolve_framework_route_table::{RootedRouteTable, cached_table};
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;
use std::sync::MutexGuard;

/// The framework's locked cache through `cached_table`, current for the `+page.svelte` routes of `ctx`.
pub(crate) fn cached_sveltekit_table<'f>(
    framework: &'f SveltekitRouterFramework,
    ctx: &dyn ResolutionContext,
) -> MutexGuard<'f, (Vec<Node>, RootedRouteTable)> {
    cached_table(&framework.table_cache, sveltekit_route_nodes(ctx), sveltekit_table_of)
}
