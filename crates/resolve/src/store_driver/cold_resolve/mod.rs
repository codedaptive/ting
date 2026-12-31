mod absorb_batch;
mod cold_pool;
mod cold_resolve_failed;
mod cold_resolve_output;
mod cold_run;
mod cold_tally;
mod estimate_cold_resolve_peak_bytes;
mod join_workers;
mod pool_guard;
mod pool_state;
mod resolve_cold_in_memory;
mod resolve_cold_pooled;
mod resolve_cold_single;
mod round_work;
mod run_round;
mod scan_path_loads;
mod shared_rust_project;
mod shared_rust_project_seed;
mod worker_loop;

use super::{parallel_chunks::ChunkOut, StoreResolution};
use cold_pool::ColdPool;
use cold_run::ColdRun;
use cold_tally::ColdTally;
use pool_guard::PoolGuard;
use pool_state::PoolState;
use round_work::RoundWork;
use shared_rust_project::SharedRustProject;
type ChunkRunner<'a> = dyn Fn(
        &crate::driver::ReferenceResolver<'_>,
        &[::shared::UnresolvedReference],
        &mut dyn FnMut(usize),
    ) -> ChunkOut
    + Sync
    + 'a;
pub use cold_resolve_failed::ColdResolveFailed;
pub use cold_resolve_output::ColdResolveOutput;
pub use estimate_cold_resolve_peak_bytes::estimate_cold_resolve_peak_bytes;
pub use resolve_cold_in_memory::resolve_cold_in_memory;
#[cfg(test)]
mod absorb_batch_tests;
#[cfg(test)]
mod cold_pool_tests;
#[cfg(test)]
mod cold_resolve_failed_tests;
#[cfg(test)]
mod cold_resolve_output_tests;
#[cfg(test)]
mod cold_run_tests;
#[cfg(test)]
mod cold_tally_tests;
#[cfg(test)]
mod estimate_cold_resolve_peak_bytes_tests;
#[cfg(test)]
mod join_workers_tests;
#[cfg(test)]
mod pool_guard_tests;
#[cfg(test)]
mod pool_state_tests;
#[cfg(test)]
mod resolve_cold_in_memory_tests;
#[cfg(test)]
mod resolve_cold_pooled_tests;
#[cfg(test)]
mod resolve_cold_single_tests;
#[cfg(test)]
mod round_work_tests;
#[cfg(test)]
mod run_round_tests;
#[cfg(test)]
mod scan_path_loads_tests;
#[cfg(test)]
mod shared_rust_project_seed_tests;
#[cfg(test)]
mod shared_rust_project_tests;
#[cfg(test)]
mod worker_loop_tests;
