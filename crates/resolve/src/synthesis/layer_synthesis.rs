use std::collections::BTreeSet;

use super::{
    is_manual_mock_path, synth_passes, synthesis_inputs, synthesize_callback_edges,
    ScopedResolutionContext, ScopedSynthesisGraph, SynthesisGraph,
};
use ::resolve_base::context::ResolutionContext;
use ::shared::{is_test_path, Edge};

pub(crate) fn layer_synthesis(
    graph: &dyn SynthesisGraph,
    ctx: &dyn ResolutionContext,
    held: &BTreeSet<String>,
) -> (Vec<Edge>, Vec<String>) {
    let scoped = ScopedSynthesisGraph::new(graph, ctx, held);
    let context = ScopedResolutionContext {
        inner: ctx,
        files: scoped.files(),
    };
    let mut edges = synthesize_callback_edges(&scoped, &context, synth_passes());
    edges.retain(|edge| {
        let source = graph.node_by_id(&edge.source);
        let target = graph.node_by_id(&edge.target);
        let touches_layer = source.iter().chain(&target).any(|node| held.contains(&node.file_path));
        touches_layer
            && (target.is_none_or(|node| !is_manual_mock_path(&node.file_path))
                || source.is_none_or(|node| is_test_path(&node.file_path)))
    });
    let mut inputs = synthesis_inputs(&context);
    inputs.retain(|path| held.contains(path));
    (edges, inputs)
}
