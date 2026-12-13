//! Route tables split by the app each route belongs to (fork frameworks/expo-router.ts:532-548).

use crate::insertion_map::InsertionMap;
use crate::route_table::RouteTable;

/// App root (`apps/web/`, or `""` for the repository root) to the routes that app serves, in the order the roots were
/// first seen. One table per app keeps a monorepo's `/login` in each app from answering for the others.
#[derive(Debug, Clone, Default)]
pub struct RootedRouteTable {
    pub by_root: InsertionMap<RouteTable>,
}
