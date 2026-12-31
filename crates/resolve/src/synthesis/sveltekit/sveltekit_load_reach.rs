use crate::synthesis::{LayerHeld, LayerReach, SynthesisGraph};
use ::resolve_base::context::ResolutionContext;
use super::sveltekit_load_edges::{route_file_stem, LOADER_EXTENSIONS};

pub(crate) fn sveltekit_load_reach(
    _graph: &dyn SynthesisGraph,
    ctx: &dyn ResolutionContext,
    held: &LayerHeld,
) -> LayerReach {
    let mut reach = LayerReach::default();
    for path in &held.paths {
        let Some(stem) = LOADER_EXTENSIONS.iter().find_map(|ext| path.strip_suffix(ext)) else {
            continue;
        };
        let component = format!("{stem}.svelte");
        if route_file_stem(&component).is_some() && ctx.is_indexed_file(&component) {
            reach.files.push(component);
        }
    }
    reach
}
