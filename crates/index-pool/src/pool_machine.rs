/// What the machine offers a resolver pool: the inputs the automatic pool size is derived from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoolMachine {
    /// Threads the process may run at once (std's `available_parallelism`, which honours cpusets and affinity).
    pub available_parallelism: usize,
    /// Bytes of memory the pool may divide among its workers (`memory_budget_bytes`).
    pub memory_budget: u64,
    /// Size in bytes of the store's database file; 0 when it does not exist yet.
    pub db_size_bytes: u64,
}
