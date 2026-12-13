//! Registering one route in an app's table (fork frameworks/expo-router.ts:571-575).

use crate::route_entry::RouteEntry;
use crate::route_table::RouteTable;
use ::shared_model::Node;

/// Maps `path` to `node` unless another route claimed the path first; a path with a `:` parameter is also added to
/// the dynamic routes, split into segments after the leading `/`.
pub fn add_route_to(table: &mut RouteTable, path: &str, node: Node) {
    if path.contains(':') {
        table.dynamic.push(RouteEntry {
            node: node.clone(),
            segs: path.split('/').skip(1).map(str::to_string).collect(),
        });
    }
    if table.exact.get(path).is_none() {
        table.exact.insert(path.to_string(), node);
    }
}
