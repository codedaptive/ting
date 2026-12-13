//! `parallel_resolve_for`: the resolver pool a resolution run gets, if any.

use index_pool::{effective_resolve_workers, PoolMachine};
use ::resolve::store_driver::ParallelResolve;

/// Where a resolution run picks its driver: `Some` sends it to `resolve_store_references_parallel` asking for
/// `effective_resolve_workers` workers (the pool starts at most 16, fewer mid-run) and the default chunk and gate;
/// `None` keeps the sequential driver over a fresh `StoreContext`. A scoped run (only some files' references) is
/// always `None`, and `machine` is read only when the worker count is automatic. An explicit count of 1 is passed
/// through: the parallel driver resolves sequentially below 2 workers.
pub(crate) fn parallel_resolve_for(
    scoped: bool,
    parallel_resolve: bool,
    resolve_workers: Option<usize>,
    machine: impl FnOnce() -> PoolMachine,
) -> Option<ParallelResolve> {
    if scoped {
        return None;
    }
    effective_resolve_workers(parallel_resolve, resolve_workers, machine).map(|workers| ParallelResolve {
        workers,
        ..ParallelResolve::default()
    })
}
