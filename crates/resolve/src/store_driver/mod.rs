//! The driver's writing side against the index database (the fork's `resolveAndPersistBatched`, the core): the
//! store's pending references (all, or those of a set of files) resolved batch by batch, over a `StoreContext` on
//! this thread or, for large batches, across a pool of reader threads (`resolve_store_references_parallel`), their
//! edges written on this thread in batch order, the failures parked, the counts returned.

mod add_stats;
pub mod cold_resolve;
mod drive_parallel;
mod drive_phases;
mod idle_every_batches;
mod keep_stored_endpoints;
mod may_pipeline;
mod owned_chunks;
mod parallel_chunks;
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
mod persist_resolved;
mod resolver_pool;
pub mod resolve_store_references;
pub mod resolve_store_references_in_files_with_progress;
pub mod resolve_store_references_parallel;
pub mod resolve_store_references_with_progress;
mod should_engage_adaptively;
mod store_resolution;
mod workers_worth_starting;
pub use cold_resolve::{
    estimate_cold_resolve_peak_bytes, resolve_cold_in_memory, ColdResolveFailed, ColdResolveOutput,
};
pub use parallel_resolve::ParallelResolve;
pub use resolve_store_references::resolve_store_references;
pub use resolve_store_references_in_files_with_progress::resolve_store_references_in_files_with_progress;
pub use resolve_store_references_parallel::resolve_store_references_parallel;
pub use resolve_store_references_with_progress::resolve_store_references_with_progress;
pub use store_resolution::StoreResolution;
#[cfg(test)]
mod add_stats_tests;
#[cfg(test)]
mod drive_parallel_tests;
#[cfg(test)]
mod drive_phases_tests;
#[cfg(test)]
mod keep_stored_endpoints_tests;
#[cfg(test)]
mod may_pipeline_tests;
#[cfg(test)]
mod owned_chunks_tests;
#[cfg(test)]
mod parallel_resolve_tests;
#[cfg(test)]
mod parallel_run_resolve_pooled_tests;
#[cfg(test)]
mod parallel_test_support;
#[cfg(test)]
mod persist_batch_tests;
#[cfg(test)]
mod should_engage_adaptively_tests;
#[cfg(test)]
mod workers_worth_starting_tests;
