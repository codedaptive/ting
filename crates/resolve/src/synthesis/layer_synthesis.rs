use std::collections::BTreeSet;

use super::{
    jsx::jsx_reach, layer_extra_reach, pass_reach, synth_passes, synthesis_inputs, synthesize_through, LayerHeld,
    LayerSynthesis, ScopedResolutionContext, ScopedSynthesisGraph, SynthesisGraph,
};
use ::resolve_base::context::ResolutionContext;

pub(crate) fn layer_synthesis(
    graph: &dyn SynthesisGraph,
    ctx: &dyn ResolutionContext,
    held: &BTreeSet<String>,
    base_changed: &BTreeSet<String>,
) -> LayerSynthesis {
    let held = LayerHeld::new(ctx, held);
    let extra = layer_extra_reach(graph, ctx, &held, base_changed);
    let mut edges = synthesize_through(graph, ctx, synth_passes(), &|pass, g, c| {
        let mut reach = pass_reach(pass.name).map(|f| f(g, c, &held)).unwrap_or_default();
        reach.nodes.extend_from_slice(&extra.nodes);
        reach.files.extend_from_slice(&extra.files);
        let context = ScopedResolutionContext::new(c, &held, &reach);
        (pass.run)(&ScopedSynthesisGraph::new(g, &held, reach), &context)
    });
    let context = ScopedResolutionContext::new(ctx, &held, &jsx_reach(graph, ctx, &held));
    let (inputs, others): (Vec<_>, Vec<_>) = synthesis_inputs(&context)
        .into_iter()
        .partition(|path| held.paths.contains(path));
    let mut unheld_inputs: BTreeSet<_> = others.into_iter().collect();
    edges.retain(|edge| {
        let ends = [graph.node_by_id(&edge.source), graph.node_by_id(&edge.target)];
        if !ends.iter().flatten().any(|node| held.paths.contains(&node.file_path)) {
            return false;
        }
        unheld_inputs.extend(ends.into_iter().flatten()
            .map(|node| node.file_path)
            .filter(|path| !held.paths.contains(path)));
        true
    });
    LayerSynthesis { edges, inputs, unheld_inputs }
}
