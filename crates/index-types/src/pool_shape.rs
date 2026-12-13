//! `pool_shape`: the extraction pool's thread count and window for a build's or a sync's options.

use crate::index_options::IndexOptions;

/// `(threads, window)` for the extraction pools (`run_watched_pool`, `run_extraction_pool`): `options.threads`, or
/// the machine's parallelism less one (the calling thread writes) and at least one when it is 0; `options.window`,
/// or four per thread plus one write batch (`files_per_batch`, at least one) when it is 0.
///
/// A pool thread takes an item only while it is within `window` of the items handed over, and the writer (the
/// calling thread) hands nothing over while it writes a batch of `files_per_batch` bundles
/// (`IndexPoolEvents::take`, or `engine::reextract`'s sink, -> `flush_bundles`). A window of one batch plus four per
/// thread lets the threads extract the next batch while that write runs, so its head is ready when the write ends
/// whenever extraction keeps pace with the write.
/// Every caller writes `files_per_batch.max(1)` bundles per transaction (`index_repo_with`, `engine::reextract`) or
/// uses the window for reading (`engine::run_sync` -> `reconcile`), where a sync's `files_per_batch` of 0 adds one.
pub fn pool_shape(options: &IndexOptions) -> (usize, usize) {
    let threads = match options.threads {
        0 => std::thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1).max(1)),
        n => n,
    };
    let window = if options.window > 0 { options.window } else { threads * 4 + options.files_per_batch.max(1) };
    (threads, window)
}
