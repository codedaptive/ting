//! The memory budget computed from the machine's sources supplied as closures, so both OS shapes are tested on text.

use crate::cgroup_memory_available::cgroup_memory_available;
use crate::darwin_memory_available::darwin_memory_available;
use crate::meminfo_available::meminfo_available;
use crate::memory_budget::memory_budget;

/// The memory budget in bytes for `os` (a `std::env::consts::OS` value): on `"linux"`, available memory from the
/// `/proc/meminfo` text bounded by the cgroup headroom read through `cgroup`; on `"macos"`, the reclaimable-inclusive
/// figure from the `vm_stat` text; elsewhere 0, so the automatic pool size is no pool. Each source is read only for
/// its own OS. An unreadable `/proc/meminfo` counts as 0 free memory, so no pool, where the fork's freemem never fails.
pub(crate) fn memory_budget_from_sources(
    os: &str,
    meminfo: &dyn Fn() -> Option<String>,
    cgroup: &dyn Fn(&str) -> Option<String>,
    vm_stat: &dyn Fn() -> Option<String>,
) -> u64 {
    match os {
        "linux" => memory_budget(
            meminfo().and_then(|text| meminfo_available(&text)).unwrap_or(0),
            cgroup_memory_available(cgroup),
            None,
        ),
        // std has no reader for the free page count the fork's freemem gives, so free memory is 0 and the budget is
        // the vm_stat figure alone. Unlike the fork, whose freemem never fails, a failed vm_stat means no pool.
        "macos" => memory_budget(0, None, vm_stat().as_deref().and_then(darwin_memory_available)),
        _ => 0,
    }
}
