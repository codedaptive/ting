//! Resolve pool sizing: how many resolver workers a run gets (the fork's `resolvePoolSize` in
//! `src/resolution/resolver-pool.ts`), and the machine it is sized against, with that machine's memory budget (the
//! fork's `memoryBudgetBytes` in `src/resolution/memory-budget.ts`).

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
pub(crate) use memory_budget_bytes::memory_budget_bytes;
pub use pool_machine::PoolMachine;
pub use read_pool_machine::read_pool_machine;
#[cfg(test)]
mod automatic_pool_size_tests;
#[cfg(test)]
mod effective_resolve_workers_tests;
#[cfg(test)]
mod memory_budget_tests;
#[cfg(test)]
mod cgroup_memory_available_tests;
#[cfg(test)]
mod darwin_memory_available_tests;
#[cfg(test)]
mod meminfo_available_tests;
#[cfg(test)]
mod memory_budget_from_sources_tests;
#[cfg(test)]
mod read_pool_machine_tests;
