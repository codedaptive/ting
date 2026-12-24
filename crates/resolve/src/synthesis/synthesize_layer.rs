use std::collections::BTreeSet;

use super::{
    layer_synthesis, unheld_inputs_unreadable, StoreSynthesisGraph, LAYER_SYNTHESIS_UNHELD_INPUTS_KEY,
};
use ::resolve_base::store_context::StoreContext;
use ::store::{Store, StoreError};

pub fn synthesize_layer(
    store: &Store,
    ctx: &StoreContext<'_>,
    updated_at: i64,
    base_changed: &BTreeSet<String>,
) -> Result<usize, StoreError> {
    let held = store.held_paths()?;
    let graph = StoreSynthesisGraph::new(store);
    let _tests = ::store::FileReads::test_scope(store)?;
    let result = layer_synthesis(&graph, ctx, &held, base_changed);
    if let Some(error) = graph.take_error().or_else(|| ctx.take_error()) {
        return Err(error);
    }
    let paths: Vec<_> = held.iter().map(String::as_str).collect();
    let inputs: Vec<_> = result.inputs.iter().map(String::as_str).collect();
    let unheld = serde_json::to_string(&result.unheld_inputs)
        .map_err(|error| unheld_inputs_unreadable(store, error))?;
    store.replace_synthesized_edges_at(&paths, &result.edges, &inputs)?;
    store.set_metadata(LAYER_SYNTHESIS_UNHELD_INPUTS_KEY, &unheld, updated_at)?;
    Ok(result.edges.len())
}
