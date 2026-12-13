//! `vue_route_table_of`: the Vue route table built from its route nodes (fork frameworks/vue-router.ts:253-290).

use crate::parse_vue_routes::parse_vue_routes;
use crate::vue_route_table::VueRouteTable;
use resolve_framework_route_table::{add_route_to, app_root_for};
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;
use std::collections::HashMap;

/// Each route under its app root, by path. A route's name is not on its node, so each file the routes came from is
/// read again with `parse_vue_routes`, and each named entry whose path is one of that file's routes is filed under
/// the name in its app (:274-286). A file that cannot be read adds no names.
pub fn vue_route_table_of(nodes: &[Node], ctx: &dyn ResolutionContext) -> VueRouteTable {
    let mut table = VueRouteTable::default();
    let mut files: Vec<(&str, String, HashMap<&str, &Node>)> = Vec::new();
    for node in nodes {
        let root = app_root_for(&node.file_path);
        add_route_to(table.routes.by_root.get_or_default(&root), &node.name, node.clone());
        match files.iter_mut().find(|(file, _, _)| *file == node.file_path) {
            Some((_, _, by_path)) => {
                by_path.insert(&node.name, node);
            }
            None => files.push((&node.file_path, root, HashMap::from([(node.name.as_str(), node)]))),
        }
    }
    for (file, root, by_path) in files {
        let Some(content) = ctx.read_file(file) else {
            continue;
        };
        let by_name = table.by_name.entry(root).or_default();
        for entry in parse_vue_routes(&content, file) {
            let (Some(name), Some(node)) = (entry.name, by_path.get(entry.path.as_str())) else {
                continue;
            };
            by_name.entry(name).or_insert_with(|| (*node).clone());
        }
    }
    table
}
