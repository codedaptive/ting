use std::collections::HashSet;

use super::alias_links::alias_links;
use super::is_value::is_value;
use crate::synthesis::jsx::{is_js_family, js_importers};
use crate::synthesis::{LayerHeld, LayerReach, SynthesisGraph};
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::shared::Node;

pub(crate) fn const_alias_reach(
    graph: &dyn SynthesisGraph,
    ctx: &dyn ResolutionContext,
    held: &LayerHeld,
) -> LayerReach {
    let imports = JsImportResolver::new();
    let driver = |n: &Node| is_value(n) && is_js_family(n.language);
    let mut pending: Vec<_> = held.nodes.iter().filter(|n| driver(n)).cloned().collect();
    let mut seen = HashSet::new();
    let mut reach = LayerReach::default();
    while let Some(alias) = pending.pop() {
        if !seen.insert(alias.id.clone()) {
            continue;
        }
        pending.extend(alias_links(&alias, ctx, &imports).into_iter().map(|(node, _)| node).filter(driver));
        if !held.paths.contains(&alias.file_path) {
            reach.nodes.push(alias);
        }
    }
    for file in js_importers(graph, ctx, held) {
        reach.nodes.extend(ctx.get_nodes_in_file(&file).into_iter().filter(driver));
    }
    reach
}
