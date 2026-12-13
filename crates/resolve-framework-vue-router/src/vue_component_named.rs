//! `vue_component_named`: the component a route names, by name alone (fork frameworks/vue-router.ts:335-349).

use resolve_framework_route_table::app_root_for;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::{Node, NodeKind};

/// The one component node named `name`, or function of a `.vue` file so named. Several: the one under `from_file`'s
/// app root, when exactly one is; an ambiguous name resolves to nothing rather than to an arbitrary one.
pub(crate) fn vue_component_named(name: &str, from_file: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    let mut candidates: Vec<Node> = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Component || (n.kind == NodeKind::Function && n.file_path.ends_with(".vue")))
        .collect();
    if candidates.len() > 1 {
        let root = app_root_for(from_file);
        candidates.retain(|n| n.file_path.starts_with(&root));
    }
    match <[Node; 1]>::try_from(candidates) {
        Ok([only]) => Some(only),
        Err(_) => None,
    }
}
