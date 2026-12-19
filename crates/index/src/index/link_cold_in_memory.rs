use std::path::Path;
use std::time::Instant;

use super::cold_graph::ColdGraph;
use super::cold_resolve::cold_resolve;
use super::cold_resolve_failed_outcome::cold_resolve_failed_outcome;
use super::cold_resolve_workers::cold_resolve_workers;
use super::resolve_step::DEFAULT_RESOLVE_BATCH;
use super::synthesis_step::synthesis_step;
use super::{elapsed_ms, IndexOptions, IndexPhase, IndexProgress, IndexResult, ResolutionOutcome};
use ::resolve::synthesis::{synthesize_store, SYNTHESIS_PENDING_KEY};
use ::resolve_base::store_context::StoreContext;
use ::store::{Store, StoreError};

pub(super) fn link_cold_in_memory(
    store: &Store,
    root: &Path,
    options: &IndexOptions,
    graph: ColdGraph,
    indexed_at: i64,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
) -> Result<(), StoreError> {
    let began = Instant::now();
    let batch = match options.resolve_batch {
        0 => DEFAULT_RESOLVE_BATCH,
        batch => batch,
    };
    let workers = cold_resolve_workers(
        options.parallel_resolve,
        options.resolve_workers,
        std::thread::available_parallelism().map_or(4, usize::from),
    );
    let mut resolving = |current| {
        progress(&IndexProgress {
            phase: IndexPhase::Resolving,
            current,
            total: graph.references.len(),
            current_file: None,
        })
    };
    resolving(0);
    let resolved = cold_resolve(root, &graph, workers, batch, &mut resolving);
    result.timings.resolve_ms = elapsed_ms(began.elapsed());
    let (mut resolution, resolved_edges, failed_refs) = match resolved {
        Ok(resolved) => resolved,
        Err(failed) => {
            result.resolution = cold_resolve_failed_outcome(&failed);
            result.success = false;
            return Ok(());
        }
    };
    drop(graph.references);

    let began = Instant::now();
    let mut storing = |current| {
        progress(&IndexProgress {
            phase: IndexPhase::Storing,
            current,
            total: result.files_discovered,
            current_file: None,
        })
    };
    storing(0);
    let report = store.write_cold_resolved(&graph.nodes, &graph.edges, &resolved_edges, &failed_refs, &graph.files)?;
    result.timings.write_ms += elapsed_ms(began.elapsed());
    result.nodes_created += report.nodes;
    result.edges_created += report.extracted_edges + report.resolved_edges;
    storing(graph.bundles);
    resolution.edges = report.resolved_edges;
    resolution.duplicate_edges = report.resolved_duplicate_edges;
    resolution.counts = store.counts()?;
    result.resolution = ResolutionOutcome::Ran(resolution);
    drop((graph.nodes, graph.edges, graph.files, resolved_edges, failed_refs));

    synthesis_step(
        result,
        progress,
        || synthesize_store(store, &StoreContext::new(store, root)),
        || store.set_metadata(SYNTHESIS_PENDING_KEY, "0", indexed_at),
        || store.counts().map(|counts| counts.edges),
    );
    result.success = !result.cancelled && !matches!(result.resolution, ResolutionOutcome::Failed { .. });
    Ok(())
}
