//! A SvelteKit route table built from its page routes (fork frameworks/sveltekit-router.ts:70-106).

use resolve_framework_route_table::{RootedRouteTable, add_route_to, app_root_for};
use ::shared_model::Node;

/// Each route under its app root, in order. A route ending in optional parameters (`/a/:b?`, from `[[b]]`) also
/// serves each shorter path (`/a`), added after every route so a page serving that path itself keeps it.
pub(crate) fn sveltekit_table_of(nodes: &[Node]) -> RootedRouteTable {
    let mut table = RootedRouteTable::default();
    let mut shortened: Vec<(String, String, &Node)> = Vec::new();
    for node in nodes {
        let root = app_root_for(&node.file_path);
        add_route_to(table.by_root.get_or_default(&root), &node.name, node.clone());
        let mut segs: Vec<&str> = node.name.split('/').skip(1).collect();
        while segs.len() > 1 && segs.last().is_some_and(|seg| is_optional_param(seg)) {
            segs.pop();
            shortened.push((root.clone(), format!("/{}", segs.join("/")), node));
        }
    }
    for (root, path, node) in shortened {
        let routes = table.by_root.get_or_default(&root);
        if routes.exact.get(&path).is_none() {
            add_route_to(routes, &path, node.clone());
        }
    }
    table
}

/// `:id?`: a parameter SvelteKit serves the route with or without (sveltekit-router.ts:70-73).
fn is_optional_param(seg: &str) -> bool {
    seg.starts_with(':') && seg.ends_with('?')
}
