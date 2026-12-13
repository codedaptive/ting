//! One app's routes (fork frameworks/expo-router.ts:604-609).

use crate::insertion_map::InsertionMap;
use crate::route_entry::RouteEntry;
use ::shared_model::Node;

/// Every route path an app serves mapped to its route node (the first route to claim a path keeps it), plus the
/// parameterized routes in the order they were added. The fork's `source` identity field is not ported: the
/// SvelteKit resolver keeps its own snapshot to decide when to rebuild.
#[derive(Debug, Clone, Default)]
pub struct RouteTable {
    pub exact: InsertionMap<Node>,
    pub dynamic: Vec<RouteEntry>,
}
