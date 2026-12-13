//! `resolve_step`: the resolution step over every pending reference at the end of a cold build or a sync's sweep,
//! or why it did not run.

use std::path::Path;

use crate::resolve_scoped_step::resolve_scoped_step;
use index_types::{IndexOptions, IndexResult, ResolutionOutcome};
use index_data::IndexProgress;
use ::store::Store;

/// Pending references per batch when `IndexOptions::resolve_batch` is 0: the fork's 5,000
/// (`resolveAndPersistBatched`, `src/resolution/index.ts:2718`). The CLI command watchdog
/// (`crates/cli-index/src/index_commands/with_command_supervision.rs:15-18`, pulsed from the indexer's progress
/// callback at `crates/cli-index/src/index_commands/build_index.rs:36-37`) sees liveness through real progress and
/// database/WAL changes, never a heartbeat thread. `resolve::store_driver`'s `resolve_store_references_with_progress`
/// and `resolve_store_references_in_files_with_progress` report progress at least every 100 references tried inside
/// a batch, as the fork's `maybeYield` does (`index.ts:2561-2564`), so the watchdog's sign of life does not depend
/// on batch size. Batch boundaries do not change the graph
/// (`rit_a_cold_build_of_swift_in_batches_of_100_resolves_the_same_graph_as_one_batch` in
/// `crates/tessera/tests/sync/index_resolution.rs`).
pub(super) const DEFAULT_RESOLVE_BATCH: usize = 5_000;

/// `resolve_scoped_step` over every pending reference in `store` (no file filter): a cold build's resolution and a
/// sync's sweep (`sweep_step`). Its doc gives the outcome, the counts and the progress reports.
pub fn resolve_step(
    store: &Store,
    root: &Path,
    options: &IndexOptions,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
) -> ResolutionOutcome {
    resolve_scoped_step(store, root, options, result, progress, None)
}
