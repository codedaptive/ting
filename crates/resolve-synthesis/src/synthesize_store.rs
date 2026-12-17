//! The store synthesis entry point (fork 4fdda779, callback-synthesizer.ts:5471-5719).

use crate::synth_passes::synth_passes;
use crate::synthesis_inputs::synthesis_inputs;
use crate::synthesize_callback_edges::synthesize_callback_edges;
use crate::write_synthesized_edges::write_synthesized_edges;
use resolve_synthesis_graph::StoreSynthesisGraph;
use ::resolve_base_store::StoreContext;
use graph_data::GraphError;
use graph_api::{IndexRead, SynthesisWrites};

/// Synthesize over the whole graph and replace the stored synthesized edges and synthesis inputs with the result,
/// so a rerun leaves the store as a cold build would (the passes read through the staged view, which hides stored
/// synthesized edges); a read error is
/// returned before any write (4fdda779, callback-synthesizer.ts:5471-5719). Ungated: the cold build's entry (fork
/// resolution/index.ts:3225-3245), called by `crates/index/src/index/index_repo_with.rs` through
/// `crates/index/src/index/synthesis_step.rs`. A sync reaches synthesis through the gated `refresh_synthesis`, which
/// `run_sync` (`crates/index/src/engine/run_sync.rs`) calls through `refresh_step` (the fork's sync reaches
/// `refreshSynthesis`, resolution/index.ts:3310-3325).
pub fn synthesize_store(store: &(impl IndexRead + SynthesisWrites), ctx: &StoreContext<'_>) -> Result<usize, GraphError> {
    synthesize_with(store, &StoreSynthesisGraph::new(store), ctx)
}

pub(crate) fn synthesize_with(
    store: &dyn SynthesisWrites,
    graph: &StoreSynthesisGraph<'_>,
    ctx: &StoreContext<'_>,
) -> Result<usize, GraphError> {
    let edges = synthesize_callback_edges(graph, ctx, synth_passes());
    let inputs = synthesis_inputs(ctx);
    if let Some(error) = graph.errors.take().or_else(|| ctx.errors.take()) {
        return Err(error);
    }
    let input_refs: Vec<&str> = inputs.iter().map(String::as_str).collect();
    write_synthesized_edges(store, &edges, &input_refs)
}
