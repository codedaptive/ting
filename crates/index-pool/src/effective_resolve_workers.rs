use crate::automatic_pool_size::automatic_pool_size;
use crate::pool_machine::PoolMachine;

/// Most workers an explicit count may ask for.
const MAX_EXPLICIT_WORKERS: usize = 16;

/// How many resolver workers a run gets; `None` means resolve sequentially. This is the one place the count is
/// derived. With parallel resolution off there is no pool. An explicit count of 0 disables the pool; any other is
/// capped at 16, whatever the machine (the resolve driver starts at most 16 workers, none below 2, and a mid-run
/// start caps the count by the remaining work; `automatic_pool_size` caps an automatic count at 4). With no explicit
/// count the size comes from the machine, which `machine` reads; it is called only in that case.
pub fn effective_resolve_workers(
    parallel_resolve: bool,
    resolve_workers: Option<usize>,
    machine: impl FnOnce() -> PoolMachine,
) -> Option<usize> {
    if !parallel_resolve {
        return None;
    }
    match resolve_workers {
        Some(0) => None,
        Some(workers) => Some(workers.min(MAX_EXPLICIT_WORKERS)),
        None => automatic_pool_size(&machine()),
    }
}
