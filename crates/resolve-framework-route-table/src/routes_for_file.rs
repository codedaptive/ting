//! The routes of the app a file belongs to (fork frameworks/expo-router.ts:550-569).

use crate::rooted_route_table::RootedRouteTable;
use crate::route_table::RouteTable;
use std::cmp::Reverse;

/// The table of the longest app root `file` starts with, so a nested app wins over its parent; `None` when the file
/// is under no root. The root `""` covers every file.
pub fn routes_for_file<'t>(table: &'t RootedRouteTable, file: &str) -> Option<&'t RouteTable> {
    table
        .by_root
        .iter()
        .filter(|(root, _)| file.starts_with(root))
        // `min_by_key` keeps the first of equal keys, as the fork's strict `>` does.
        .min_by_key(|(root, _)| Reverse(root.len()))
        .map(|(_, routes)| routes)
}
