use std::collections::BTreeSet;

use super::{layer_synthesis, LayerSynthesisWriter, StoreSynthesisGraph};
use ::resolve_base::store_context::StoreContext;
use ::store::{Store, StoreError};

pub fn synthesize_layer(
    store: &Store,
    ctx: &StoreContext<'_>,
    held: &BTreeSet<String>,
    writer: &dyn LayerSynthesisWriter,
) -> Result<usize, StoreError> {
    let _tests = store.test_scope()?;
    let graph = StoreSynthesisGraph::new(store);
    let (edges, inputs) = layer_synthesis(&graph, ctx, held);
    if let Some(error) = graph.take_error().or_else(|| ctx.take_error()) {
        return Err(error);
    }
    let input_refs: Vec<_> = inputs.iter().map(String::as_str).collect();
    writer.replace_synthesized_edges_for_paths(held, &edges, &input_refs)?;
    Ok(edges.len())
}
