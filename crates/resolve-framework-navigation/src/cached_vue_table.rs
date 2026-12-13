//! `cached_vue_table`: the resolver's Vue route table, rebuilt only when the routes change (fork
//! frameworks/vue-router.ts:251-256).

use resolve_framework_vue_router::{VueRouteTable, vue_route_nodes, vue_route_table_of};
use crate::vue_router_framework::VueRouterFramework;
use resolve_framework_route_table::cached_table;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;
use std::sync::MutexGuard;

/// The framework's locked cache through `cached_table`, current for the config-declared routes of `ctx`; a rebuild
/// re-reads their files from `ctx` for the route names.
pub(crate) fn cached_vue_table<'f>(
    framework: &'f VueRouterFramework,
    ctx: &dyn ResolutionContext,
) -> MutexGuard<'f, (Vec<Node>, VueRouteTable)> {
    cached_table(&framework.table_cache, vue_route_nodes(ctx), |nodes| vue_route_table_of(nodes, ctx))
}
