use super::{synthesize_through, SynthPass, SynthesisGraph};
use ::resolve_base::context::ResolutionContext;
use ::shared::Edge;

pub fn synthesize_callback_edges(
    graph: &dyn SynthesisGraph,
    ctx: &dyn ResolutionContext,
    passes: &[SynthPass],
) -> Vec<Edge> {
    synthesize_through(graph, ctx, passes, &|pass, g, c| (pass.run)(g, c))
}
