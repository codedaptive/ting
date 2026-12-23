use std::cell::OnceCell;
use std::collections::BTreeSet;

use super::const_alias::const_alias_reach;
use super::jsx::{js_importers, jsx_reach};
use super::{
    layer_extra_reach, pass_reach, synth_passes, synthesis_inputs, synthesize_through, LayerHeld,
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
    let importers = OnceCell::new();
    let mut edges = synthesize_through(graph, ctx, synth_passes(), &|pass, g, c| {
        let files = || importers.get_or_init(|| js_importers(g, c, &held));
        let mut reach = match pass.name {
            "jsxEdges" => jsx_reach(files()),
            "constAliasEdges" => const_alias_reach(c, &held, files()),
            name => pass_reach(name).map(|f| f(g, c, &held)).unwrap_or_default(),
        };
        reach.nodes.extend_from_slice(&extra.nodes);
        reach.files.extend_from_slice(&extra.files);
        let context = ScopedResolutionContext::new(c, &held, &reach);
        (pass.run)(&ScopedSynthesisGraph::new(g, &held, reach), &context)
    });
    let context = ScopedResolutionContext::new(ctx, &held, &jsx_reach(&js_importers(graph, ctx, &held)));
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
