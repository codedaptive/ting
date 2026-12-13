/// The bytes pool sizing divides, from free memory, the cgroup headroom and the macOS reclaimable-inclusive reading
/// (the fork's `memoryBudgetBytes`): inside a cgroup, the smaller of free memory and its headroom; otherwise the
/// darwin reading where there is one, never below free memory.
pub(crate) fn memory_budget(free: u64, cgroup: Option<u64>, darwin: Option<u64>) -> u64 {
    if let Some(cgroup) = cgroup {
        return free.min(cgroup);
    }
    // The darwin reading includes the free pages, so the max is the darwin figure unless its parse undercounts.
    darwin.map_or(free, |darwin| free.max(darwin))
}
