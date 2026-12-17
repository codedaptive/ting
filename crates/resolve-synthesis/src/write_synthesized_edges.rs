//! Whole-set edge persistence (fork 4fdda779, synthesis-stage.ts `publish`; callback-synthesizer.ts:5712-5719).

use ::shared_model::Edge;
use graph_data::GraphError;
use graph_api::SynthesisWrites;

/// Replace every synthesized edge with `edges` and the recorded synthesis inputs with `input_files`, in one store
/// transaction that inserts in chunks of 2000 (`Store::replace_synthesized_edges`). Returns `edges.len()`, which
/// counts the duplicates the store ignores (fork callback-synthesizer.ts:5712-5719).
pub fn write_synthesized_edges(
    store: &dyn SynthesisWrites,
    edges: &[Edge],
    input_files: &[&str],
) -> Result<usize, GraphError> {
    store.replace_synthesized_edges(edges, input_files)?;
    Ok(edges.len())
}
