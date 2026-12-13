//! `link_and_prune`: a cold build's resolution, synthesis, success and vocabulary prune after its writes.

use std::path::Path;

use crate::resolve_step::resolve_step;
use crate::synthesis_step::synthesis_step;
use index_types::{IndexOptions, IndexResult, ResolutionOutcome};
use index_data::IndexProgress;
use ::resolve_synthesis::synthesize_store;
use ::resolve_synthesis_graph::SYNTHESIS_PENDING_KEY;
use ::resolve_base_store::StoreContext;
use ::store::Store;

/// The build's work after the writes, in order: resolution (`resolve_step`, inside the store's bulk index window,
/// `Store::with_bulk_index_window`, when it will run), synthesis (`synthesis_step`, after it, outside the window), the
/// result's `success`, and, when it succeeded over an existing graph (`fresh` false), the vocabulary prune. It runs
/// beside the sidecar rebuild (`rebuild_search_beside`); the prune is the last of them, and the build's finish
/// (`finish_index_build`) follows it before the sidecar's stamp. A failed prune is ignored.
pub fn link_and_prune(
    store: &Store,
    root: &Path,
    options: &IndexOptions,
    fresh: bool,
    indexed_at: i64,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
) {
    // Only resolve_step is inside the window: synthesis reads edges by target (edges_in), and the window drops
    // idx_edges_target_kind. The window's seven dropped indexes are rebuilt once after the resolve's writes instead
    // of maintained per row. The guard copies resolve_scoped_step.rs:45, so a resolve that would return NotRun opens
    // no window. A Kit failure is never hidden: a failed drop means the resolve never runs and resolution is Failed;
    // a failed recreate after the resolve committed is Failed too, and the next `open_writer` recreates the indexes.
    result.resolution = if !result.cancelled && options.resolve {
        store
            .with_bulk_index_window(|store| Ok(resolve_step(store, root, options, result, progress)))
            .unwrap_or_else(|e| ResolutionOutcome::Failed { error: e.to_string() })
    } else {
        resolve_step(store, root, options, result, progress)
    };
    synthesis_step(
        result,
        progress,
        || synthesize_store(store, &StoreContext::new(store, root)).map_err(Into::into),
        || store.set_metadata(SYNTHESIS_PENDING_KEY, "0", indexed_at),
        || store.counts().map(|counts| counts.edges),
    );
    result.success = !result.cancelled && !matches!(result.resolution, ResolutionOutcome::Failed { .. });
    let _ = (!fresh && result.success).then(|| store.prune_name_segment_vocab());
}
