//! Store driver for reference resolution.

mod drive_parallel;
mod drive_phases;
mod idle_every_batches;
mod may_pipeline;
mod owned_chunks;
mod parallel_resolve;
mod parallel_run;
mod parallel_run_batch;
mod parallel_run_begin_pooled;
mod parallel_run_persist_pooled;
mod parallel_run_persist_sequential;
mod parallel_run_phase;
mod parallel_run_read_ahead;
mod parallel_run_resolve_pooled;
mod persist_batch;
mod resolve_store_references;
mod resolve_store_references_in_files_with_progress;
mod resolve_store_references_with_progress;
mod should_engage_adaptively;

pub use drive_parallel::drive_parallel;
pub use parallel_resolve::ParallelResolve;
pub use resolve_store_references::resolve_store_references;
pub use resolve_store_references_in_files_with_progress::resolve_store_references_in_files_with_progress;
pub use resolve_store_references_with_progress::resolve_store_references_with_progress;

mod keep_stored_endpoints;
mod persist_resolved;

/// A graph and its atomic commit operation. The driver reports progress only after a successful commit.
pub struct ResolutionWriter<'a> {
    pub graph: &'a dyn graph_api::IndexRead,
    pub scope: &'a dyn graph_api::SyncReads,
    pub commit: Box<graph_api::CommitResolution<'a>>,
}
