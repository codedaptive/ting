//! Gather memory limits from the operating system and cgroup files.

use std::fs;
use std::process::Command;

use crate::memory_budget_from_sources::memory_budget_from_sources;

/// The memory budget of this machine in bytes: `memory_budget_from_sources` for the running OS, fed the real
/// `/proc/meminfo`, cgroup files and `vm_stat` output.
pub(crate) fn memory_budget_bytes() -> u64 {
    memory_budget_from_sources(
        std::env::consts::OS,
        &|| fs::read_to_string("/proc/meminfo").ok(),
        &|path| fs::read_to_string(path).ok(),
        &vm_stat,
    )
}

/// The text `/usr/bin/vm_stat` prints, or `None` when it cannot run, fails or prints something other than UTF-8.
/// Unlike the fork's call it has no time limit: std's `Command` offers none.
fn vm_stat() -> Option<String> {
    let output = Command::new("/usr/bin/vm_stat").output().ok().filter(|output| output.status.success())?;
    String::from_utf8(output.stdout).ok()
}
