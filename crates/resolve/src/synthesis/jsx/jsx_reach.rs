use super::js_importers;
use crate::synthesis::{LayerHeld, LayerReach, SynthesisGraph};
use ::resolve_base::context::ResolutionContext;

pub(crate) fn jsx_reach(
    graph: &dyn SynthesisGraph,
    ctx: &dyn ResolutionContext,
    held: &LayerHeld,
) -> LayerReach {
    LayerReach { files: js_importers(graph, ctx, held).into_iter().collect(), nodes: Vec::new() }
}
