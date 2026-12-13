//! `vue_route_nodes`: the route nodes a Vue route table holds (fork frameworks/vue-router.ts:232-249,254).

use crate::vue_route_id::vue_route_id;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::{Node, NodeKind};

/// The extensions of the TypeScript, JavaScript and Vue files `extract` reads routes from.
const ROUTE_FILE_EXTENSIONS: [&str; 7] = [".vue", ".ts", ".mts", ".cts", ".js", ".mjs", ".cjs"];

/// The route nodes this resolver's `extract` emitted (id `route:<file>:<line>:<path>:vue`, rebuilt from the node)
/// whose path starts with `/`, read file by file, in file order, from the indexed files with one of those extensions:
/// `ResolutionContext` has no by-kind lookup.
pub fn vue_route_nodes(ctx: &dyn ResolutionContext) -> Vec<Node> {
    ctx.get_all_files()
        .iter()
        .filter(|file| ROUTE_FILE_EXTENSIONS.iter().any(|ext| file.ends_with(ext)))
        .flat_map(|file| ctx.get_nodes_in_file(file))
        .filter(|node| {
            node.kind == NodeKind::Route
                && node.id == vue_route_id(&node.file_path, node.start_line, &node.name)
                && node.name.starts_with('/')
        })
        .collect()
}
