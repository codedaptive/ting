use std::sync::Arc;

use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

use super::is_js_family::is_js_family;

pub(super) fn jsx_candidate_files<'a>(
    ctx: &'a dyn ResolutionContext,
) -> impl Iterator<Item = (String, Arc<[Node]>)> + 'a {
    ctx.get_all_files().into_iter().filter_map(move |file| {
        let nodes = ctx.shared_nodes_in_file(&file);
        nodes
            .iter()
            .any(|node| is_js_family(node.language))
            .then_some((file, nodes))
    })
}
