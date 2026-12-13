//! `VueRouteTable`: the Vue routes by app, by path and by name (fork frameworks/vue-router.ts:224-230).
//! A type-only unit: it has no function of its own, so no sibling test.

use resolve_framework_route_table::RootedRouteTable;
use ::shared_model::Node;
use std::collections::HashMap;

/// Each app's routes by path (`routes`), and by name per app root (`by_name`), for `router.push({ name: 'login' })`.
/// The first route to claim a name keeps it.
#[derive(Debug, Clone, Default)]
pub struct VueRouteTable {
    pub routes: RootedRouteTable,
    pub by_name: HashMap<String, HashMap<String, Node>>,
}
