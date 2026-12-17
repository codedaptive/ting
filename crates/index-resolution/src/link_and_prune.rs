use crate::synthesis_step::synthesis_step;
use graph_data::GraphError;
use graph_api::{MetadataWrites, ProjectGraph, SynthesisWrites};
use index_data::IndexProgress;
use index_types::{IndexResult, ResolutionOutcome};
use resolve_base_store::StoreContext;
use resolve_synthesis::synthesize_store;
use resolve_synthesis_graph::SYNTHESIS_PENDING_KEY;
use std::path::Path;

/// Finish resolution before synthesis reads target edges. Prune only after a successful rebuild.
/// The caller supplies the database window around resolution and the vocabulary maintenance operation.
pub fn link_and_prune(
    store: &(impl ProjectGraph + MetadataWrites + SynthesisWrites),
    root: &Path,
    fresh: bool,
    indexed_at: i64,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
    resolve: impl FnOnce(&mut IndexResult, &mut dyn FnMut(&IndexProgress)) -> Result<ResolutionOutcome, GraphError>,
    prune: impl FnOnce(),
) {
    result.resolution = resolve(result, progress)
        .unwrap_or_else(|e| ResolutionOutcome::Failed { error: e.to_string() });
    synthesis_step(
        result,
        progress,
        || synthesize_store(store, &StoreContext::new(store, root)),
        || store.set_metadata(SYNTHESIS_PENDING_KEY, "0", indexed_at),
        || store.counts().map(|counts| counts.edges),
    );
    result.success = !result.cancelled && !matches!(result.resolution, ResolutionOutcome::Failed { .. });
    if !fresh && result.success {
        prune();
    }
}
