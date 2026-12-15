use index_data::IndexProgress;
use index_resolution::{link_and_prune, resolve_scoped_step};
use index_types::{IndexOptions, IndexResult};
use resolve_store_parallel::{resolve_store_references_parallel, store_writer};
use std::path::Path;
use store_handle::Store;

/// Only an enabled resolution pass needs the bulk window. Synthesis needs the indexes back in place.
pub(super) fn link(
    store: &Store,
    root: &Path,
    options: &IndexOptions,
    fresh: bool,
    indexed_at: i64,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
) {
    link_and_prune(store, root, fresh, indexed_at, result, progress, |result, progress| {
        let bulk = !result.cancelled && options.resolve;
        let mut run = |graph: &Store| resolve_scoped_step(
            graph, store_writer, resolve_store_references_parallel, root, options, result, progress, None,
        );
        if bulk {
            Ok(store.with_bulk_index_window(|graph| Ok(run(graph)))?)
        } else {
            Ok(run(store))
        }
    }, || { let _ = store.prune_name_segment_vocab(); });
}
