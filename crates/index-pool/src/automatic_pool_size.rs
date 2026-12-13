use crate::pool_machine::PoolMachine;

/// Most workers the automatic size gives (the fork's `MAX_RESOLVE_WORKERS`).
const MAX_RESOLVE_WORKERS: usize = 4;
/// Least memory one worker is assumed to hold, whatever the database size.
const MIN_WORKER_BYTES: f64 = 256.0 * 1024.0 * 1024.0;
/// Most memory one worker is assumed to hold, however large the database.
const MAX_WORKER_BYTES: f64 = 1.5 * 1024.0 * 1024.0 * 1024.0;

/// The resolver pool size the machine can carry, or `None` to resolve sequentially (the fork's `resolvePoolSize`
/// without an explicit count): one core is left for the main thread, and each worker is assumed to hold a fifth of
/// the database, within fixed bounds, out of 70% of the memory budget; the smaller of the two limits wins.
pub(crate) fn automatic_pool_size(machine: &PoolMachine) -> Option<usize> {
    // Workers hold real heap at scale: six of them OOM-killed a 7GB container, so memory caps the count as well as
    // cores. Below two workers the pool loses to sequential resolution, so it is not built at all.
    let cpu_cap = machine.available_parallelism.saturating_sub(1).min(MAX_RESOLVE_WORKERS);
    let per_worker = (machine.db_size_bytes as f64 * 0.2).clamp(MIN_WORKER_BYTES, MAX_WORKER_BYTES);
    let mem_cap = (machine.memory_budget as f64 * 0.7 / per_worker).floor() as usize;
    let size = cpu_cap.min(mem_cap);
    (size >= 2).then_some(size)
}
