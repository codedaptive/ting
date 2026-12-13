//! Choose a resolver worker count within the machine’s memory budget.

mod automatic_pool_size;
mod cgroup_memory_available;
mod darwin_memory_available;
mod effective_resolve_workers;
mod meminfo_available;
mod memory_budget;
mod memory_budget_bytes;
mod memory_budget_from_sources;
mod pool_machine;
mod read_pool_machine;

pub use effective_resolve_workers::effective_resolve_workers;
pub use pool_machine::PoolMachine;
pub use read_pool_machine::read_pool_machine;

#[cfg(feature = "test-support")]
pub use cgroup_memory_available::cgroup_memory_available;
#[cfg(feature = "test-support")]
pub use memory_budget_from_sources::memory_budget_from_sources;
