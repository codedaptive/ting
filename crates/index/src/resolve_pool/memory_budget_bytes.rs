use std::fs;
use std::process::Command;

use super::memory_budget_from_sources::memory_budget_from_sources;

pub fn memory_budget_bytes() -> u64 {
    memory_budget_from_sources(
        std::env::consts::OS,
        &|| fs::read_to_string("/proc/meminfo").ok(),
        &|path| fs::read_to_string(path).ok(),
        &vm_stat,
    )
}

fn vm_stat() -> Option<String> {
    let output = Command::new("/usr/bin/vm_stat").output().ok().filter(|output| output.status.success())?;
    String::from_utf8(output.stdout).ok()
}
