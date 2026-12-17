//! `resolve_scoped_step`: the resolution step over every pending reference or only some files' ones, or why it did
//! not run.

use std::path::Path;
use std::time::Instant;

use index_time::elapsed_ms;
use crate::parallel_resolve_for::parallel_resolve_for;
use index_types::{IndexOptions, IndexResult, ResolutionOutcome};
use index_data::{IndexPhase, IndexProgress};
use index_pool::read_pool_machine;
use ::resolve_store_driver::resolve_store_references_in_files_with_progress;
use resolve_store_driver::{ParallelResolve, ResolutionWriter};
use resolve_store_results::StoreResolution;
use ::resolve_store_driver::resolve_store_references_with_progress;
use ::resolve_base_resolver::JsImportResolver;
use ::resolve_base_store::StoreContext;
use graph_data::GraphError;
use graph_api::ProjectGraph;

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

/// Resolve named paths sequentially, including an empty scope. For a whole graph the pool policy
/// chooses between the supplied parallel driver and the graph writer. Only successful runs add edges.
/// A cancelled or disabled build skips both drivers and emits no progress.
pub fn resolve_scoped_step<G: ProjectGraph>(
    store: &G,
    writer: impl FnOnce(&G) -> ResolutionWriter<'_>,
    parallel_run: impl FnOnce(&G, &Path, ParallelResolve, usize, &mut dyn FnMut(usize)) -> Result<StoreResolution, GraphError>,
    root: &Path,
    options: &IndexOptions,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
    files: Option<&[String]>,
) -> ResolutionOutcome {
    if result.cancelled || !options.resolve {
        let reason = if result.cancelled {
            "the build was cancelled before resolution"
        } else {
            "resolution was turned off (IndexOptions::resolve)"
        };
        return ResolutionOutcome::NotRun { reason: reason.into() };
    }
    let began = Instant::now();
    let total = result.references_stored;
    let batch = if options.resolve_batch > 0 {
        options.resolve_batch
    } else {
        DEFAULT_RESOLVE_BATCH
    };
    let mut report = |current| {
        progress(&IndexProgress {
            phase: IndexPhase::Resolving,
            current,
            total,
            current_file: None,
        })
    };
    report(0);
    let pool = parallel_resolve_for(files.is_some(), options.parallel_resolve, options.resolve_workers, || {
        read_pool_machine(store.layer_id().path())
    });
    let resolved = if let Some(parallel) = pool {
        parallel_run(store, root, parallel, batch, &mut report)
    } else {
        let ctx = StoreContext::new(store, root);
        let imports = JsImportResolver::new();
        let writer = writer(store);
        let run = match files {
            Some(files) => resolve_store_references_in_files_with_progress(
                &writer, &ctx, Some(&imports), files, batch, &mut report,
            ),
            None => resolve_store_references_with_progress(&writer, &ctx, Some(&imports), batch, &mut report),
        };
        match (run, ctx.errors.take()) {
            (Ok(_), Some(error)) => Err(error),
            (run, _) => run,
        }
    };
    let outcome = match resolved {
        Err(error) => ResolutionOutcome::Failed { error: error.to_string() },
        Ok(run) => {
            result.edges_created += run.edges;
            ResolutionOutcome::Ran(run)
        }
    };
    result.timings.resolve_ms = elapsed_ms(began.elapsed());
    outcome
}
