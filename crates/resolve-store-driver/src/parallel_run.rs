//! `ParallelRun`: the state of one `drive_parallel` run.

use std::time::Duration;

use crate::parallel_resolve::ParallelResolve;
use resolve_resolver_pool::ResolverPool;
use resolve_store_results::StoreResolution;
use resolve_driver::ReferenceResolver;
use ::resolve_base_store::StoreContext;
use crate::ResolutionWriter;

/// What `drive_parallel` carries from batch to batch, all on the calling thread: the writer's own context and
/// resolver (sequential batches, and every write), the pool while it lives, and what adaptive engagement measures.
pub(crate) struct ParallelRun<'r, 'scope> {
    pub(crate) store: &'r ResolutionWriter<'r>,
    pub(crate) idle: &'r dyn Fn() -> Result<(), graph_data::GraphError>,
    pub(crate) ctx: &'r StoreContext<'r>,
    pub(crate) resolver: &'r ReferenceResolver<'r>,
    pub(crate) options: ParallelResolve,
    /// The fewest references a batch holds for the pool to take it.
    pub(crate) fan_out_from: usize,
    /// Pending references when the run began.
    pub(crate) total: usize,
    /// Starts a pool of the given size in the run's thread scope.
    pub(crate) start: &'r mut dyn FnMut(usize) -> Option<ResolverPool<'scope>>,
    /// The pool; `None` before it starts, when it could not, and for good after it fails.
    pub(crate) pool: Option<ResolverPool<'scope>>,
    /// Whether `start` was called; the pool starts at most once per run.
    pub(crate) engage_tried: bool,
    /// Wall time and references of the sequential batches before any start was tried, for the projection.
    pub(crate) sequential_time: Duration,
    pub(crate) sequential_refs: usize,
    /// Batches run while a pool lived since the cadence last held it idle, counted to `IDLE_EVERY_BATCHES`.
    pub(crate) batches_since_idle: usize,
    pub(crate) out: StoreResolution,
    pub(crate) progress: &'r mut dyn FnMut(usize),
}
